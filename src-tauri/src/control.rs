//! Debug-only control for a running Aside process, plus a release single-instance lock.
//!
//! A second debug launch with a command talks to the first process and does not
//! open another window. Release builds do not listen for those commands. A
//! second release launch exits so the tray stays a single icon. These command
//! names are the protocol a later public control CLI will keep. This is not
//! the `aside-character` validator.

use tauri::AppHandle;

#[cfg(any(debug_assertions, test))]
use std::{
    env,
    path::{Path, PathBuf},
};

#[cfg(any(debug_assertions, test))]
use crate::{
    pomodoro::{TRIGGER_BREAK_COMPLETED, TRIGGER_TRAY_TEST, TRIGGER_WORK_COMPLETED},
    random::TRIGGER_RANDOM,
};

#[cfg(debug_assertions)]
use std::{
    fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    process,
    sync::Mutex,
    thread,
    time::Duration,
};

#[cfg(debug_assertions)]
use tauri::Manager;

#[cfg(debug_assertions)]
use crate::{
    character::{self, Diagnostic, MutationStatus},
    lock, Runtime,
};

#[cfg(any(debug_assertions, test))]
const USAGE: &str = "\
Commands:
  aside appearance
  aside send-away
  aside random
  aside work-complete
  aside break-complete
  aside import <folder>
  aside quit";

#[cfg(debug_assertions)]
const COMMAND_LIMIT: usize = 64 * 1024;

#[cfg(any(debug_assertions, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Appearance,
    SendAway,
    Random,
    WorkComplete,
    BreakComplete,
    Import(PathBuf),
    Quit,
}

#[cfg(debug_assertions)]
enum Perform {
    Done,
    Quit,
}

pub fn prepare_debug_control() {
    #[cfg(debug_assertions)]
    prepare_debug_listener();
    #[cfg(not(debug_assertions))]
    ensure_single_instance();
}

pub(crate) fn install(app: &AppHandle) {
    #[cfg(debug_assertions)]
    start_debug_listener(app);
    #[cfg(not(debug_assertions))]
    {
        let _ = app;
    }
}

pub(crate) fn flush_pending(app: &AppHandle) {
    #[cfg(debug_assertions)]
    flush_pending_command(app);
    #[cfg(not(debug_assertions))]
    {
        let _ = app;
    }
}

#[cfg(any(debug_assertions, test))]
fn parse_args(args: &[String]) -> Result<Option<Command>, String> {
    let Some(verb) = args.first() else {
        return Ok(None);
    };
    if args.len() > 1 && verb != "import" {
        return Err(format!("Unexpected argument \"{}\".\n{USAGE}", args[1]));
    }
    let command = match verb.as_str() {
        "appearance" => Command::Appearance,
        "send-away" => Command::SendAway,
        "random" => Command::Random,
        "work-complete" => Command::WorkComplete,
        "break-complete" => Command::BreakComplete,
        "quit" => Command::Quit,
        "import" => {
            if args.len() == 1 {
                return Err(format!("import needs a folder.\n{USAGE}"));
            }
            Command::Import(absolute_folder(&args[1..].join(" ")))
        }
        other => return Err(format!("Unknown command \"{other}\".\n{USAGE}")),
    };
    if let Command::Import(path) = &command {
        reject_reserved_path_chars(path)?;
    }
    Ok(Some(command))
}

#[cfg(any(debug_assertions, test))]
fn absolute_folder(path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

#[cfg(any(debug_assertions, test))]
fn reject_reserved_path_chars(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    if text.contains(['\n', '\r', '\t']) {
        Err("The folder path cannot contain tabs or newlines.".into())
    } else if path.to_str().is_none() {
        Err("The folder path must be Unicode.".into())
    } else {
        Ok(())
    }
}

#[cfg(any(debug_assertions, test))]
fn encode_line(command: &Command) -> Result<String, String> {
    let body = match command {
        Command::Appearance => "appearance".to_string(),
        Command::SendAway => "send-away".to_string(),
        Command::Random => "random".to_string(),
        Command::WorkComplete => "work-complete".to_string(),
        Command::BreakComplete => "break-complete".to_string(),
        Command::Quit => "quit".to_string(),
        Command::Import(path) => {
            let path = path.to_str().ok_or("The folder path must be Unicode.")?;
            format!("import\t{path}")
        }
    };
    Ok(format!("{body}\n"))
}

#[cfg(any(debug_assertions, test))]
fn decode_line(line: &str) -> Result<Command, String> {
    if let Some(path) = line.strip_prefix("import\t") {
        if path.is_empty() {
            return Err("import needs a folder.".into());
        }
        let path = PathBuf::from(path);
        reject_reserved_path_chars(&path)?;
        return Ok(Command::Import(path));
    }
    match line {
        "appearance" => Ok(Command::Appearance),
        "send-away" => Ok(Command::SendAway),
        "random" => Ok(Command::Random),
        "work-complete" => Ok(Command::WorkComplete),
        "break-complete" => Ok(Command::BreakComplete),
        "quit" => Ok(Command::Quit),
        "import" => Err("import needs a folder.".into()),
        other => Err(format!("Unknown command \"{other}\".")),
    }
}

#[cfg(any(debug_assertions, test))]
fn visit_trigger(command: &Command) -> Option<&'static str> {
    match command {
        Command::Appearance => Some(TRIGGER_TRAY_TEST),
        Command::Random => Some(TRIGGER_RANDOM),
        Command::WorkComplete => Some(TRIGGER_WORK_COMPLETED),
        Command::BreakComplete => Some(TRIGGER_BREAK_COMPLETED),
        Command::SendAway | Command::Import(_) | Command::Quit => None,
    }
}

#[cfg(debug_assertions)]
fn perform(app: &AppHandle, command: &Command) -> Result<Perform, String> {
    match command {
        Command::Appearance | Command::Random | Command::WorkComplete | Command::BreakComplete => {
            let trigger = visit_trigger(command).expect("visit command");
            start_visit(app, trigger).map(|_| Perform::Done)
        }
        Command::SendAway => {
            let presenting = {
                let runtime = app.state::<Runtime>();
                let appearance = lock(&runtime.appearance);
                appearance.is_presenting()
            };
            crate::send_away(app);
            if presenting {
                Ok(Perform::Done)
            } else {
                Err("No Appearance is in progress.".into())
            }
        }
        Command::Import(path) => {
            let path = path
                .to_str()
                .ok_or("The folder path must be Unicode.")?
                .to_string();
            let result = character::import_character(path, app.clone());
            match result.status {
                MutationStatus::Applied | MutationStatus::Waiting => Ok(Perform::Done),
                MutationStatus::Failed | MutationStatus::NeedsConfirmation => {
                    Err(diagnostic_summary(&result.diagnostics))
                }
            }
        }
        Command::Quit => Ok(Perform::Quit),
    }
}

#[cfg(debug_assertions)]
fn start_visit(app: &AppHandle, trigger: &str) -> Result<(), String> {
    let runtime = app.state::<Runtime>();
    let (ready, idle) = {
        let appearance = lock(&runtime.appearance);
        (appearance.is_overlay_ready(), appearance.is_idle())
    };
    drop(runtime);
    if !ready {
        return Err("The overlay is not ready yet.".into());
    }
    if !idle {
        return Err("An Appearance is already in progress.".into());
    }
    if crate::start_appearance(app, trigger) {
        Ok(())
    } else {
        Err("The Appearance did not start.".into())
    }
}

#[cfg(debug_assertions)]
fn diagnostic_summary(diagnostics: &[Diagnostic]) -> String {
    if diagnostics.is_empty() {
        return "Import failed.".into();
    }
    diagnostics
        .iter()
        .map(|diagnostic| {
            let remedy = diagnostic
                .remedy
                .as_deref()
                .map(|remedy| format!(" {remedy}"))
                .unwrap_or_default();
            format!("[{}] {}{}", diagnostic.code, diagnostic.message, remedy)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(debug_assertions)]
struct Endpoint {
    port: u16,
    pid: u32,
}

#[cfg(debug_assertions)]
struct EndpointGuard {
    path: PathBuf,
    port: u16,
    pid: u32,
}

#[cfg(debug_assertions)]
impl Drop for EndpointGuard {
    fn drop(&mut self) {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return;
        };
        let Some(endpoint) = parse_endpoint(&text) else {
            return;
        };
        if endpoint.port == self.port && endpoint.pid == self.pid {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(debug_assertions)]
enum Published {
    Connected(TcpStream),
    Unreachable,
    Absent,
}

#[cfg(debug_assertions)]
enum ClaimError {
    LostRace,
    Io(io::Error),
}

#[cfg(debug_assertions)]
static LISTENER: Mutex<Option<TcpListener>> = Mutex::new(None);
#[cfg(debug_assertions)]
static PENDING: Mutex<Option<Command>> = Mutex::new(None);
#[cfg(debug_assertions)]
static ENDPOINT: Mutex<Option<EndpointGuard>> = Mutex::new(None);

#[cfg(debug_assertions)]
fn prepare_debug_listener() {
    let args: Vec<String> = env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}");
            process::exit(2);
        }
    };

    match attach() {
        Published::Connected(stream) => {
            let code = match command {
                Some(command) => exchange(stream, &command),
                None => {
                    eprintln!("Aside is already running.");
                    0
                }
            };
            process::exit(code);
        }
        Published::Unreachable => {
            eprintln!("Aside is already running, but the debug control endpoint did not answer.");
            process::exit(1);
        }
        Published::Absent => {
            if let Some(command) = command {
                *lock(&PENDING) = Some(command);
            }
        }
    }
}

#[cfg(debug_assertions)]
fn attach() -> Published {
    for _ in 0..40 {
        match read_published() {
            Published::Connected(stream) => return Published::Connected(stream),
            Published::Unreachable => thread::sleep(Duration::from_millis(100)),
            Published::Absent => match claim() {
                Ok(()) => return Published::Absent,
                Err(ClaimError::LostRace) => thread::sleep(Duration::from_millis(50)),
                Err(ClaimError::Io(error)) => {
                    eprintln!("failed to open the debug control endpoint: {error}");
                    process::exit(1);
                }
            },
        }
    }
    Published::Unreachable
}

#[cfg(debug_assertions)]
fn claim() -> Result<(), ClaimError> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(ClaimError::Io)?;
    let port = listener.local_addr().map_err(ClaimError::Io)?.port();
    let path = endpoint_path();
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    let mut file = match file {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(ClaimError::LostRace);
        }
        Err(error) => return Err(ClaimError::Io(error)),
    };
    if let Err(error) = write_endpoint(&mut file, port) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(ClaimError::Io(error));
    }
    drop(file);
    *lock(&LISTENER) = Some(listener);
    *lock(&ENDPOINT) = Some(EndpointGuard {
        path,
        port,
        pid: process::id(),
    });
    Ok(())
}

#[cfg(debug_assertions)]
fn write_endpoint(file: &mut fs::File, port: u16) -> io::Result<()> {
    writeln!(file, "{port}")?;
    writeln!(file, "{}", process::id())?;
    file.flush()
}

#[cfg(debug_assertions)]
fn read_published() -> Published {
    let path = endpoint_path();
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Published::Absent,
        Err(_) => return Published::Unreachable,
    };
    let Some(endpoint) = parse_endpoint(&text) else {
        thread::sleep(Duration::from_millis(20));
        let reread = fs::read_to_string(&path).unwrap_or_default();
        if parse_endpoint(&reread).is_none() {
            let _ = fs::remove_file(&path);
            return Published::Absent;
        }
        return read_published();
    };
    if !process_alive(endpoint.pid) {
        let _ = fs::remove_file(&path);
        return Published::Absent;
    }
    let addr = SocketAddr::from(([127, 0, 0, 1], endpoint.port));
    match TcpStream::connect_timeout(&addr, Duration::from_millis(300)) {
        Ok(stream) => Published::Connected(stream),
        Err(_) => Published::Unreachable,
    }
}

#[cfg(debug_assertions)]
fn parse_endpoint(text: &str) -> Option<Endpoint> {
    let mut lines = text.lines();
    let port = lines.next()?.trim().parse::<u16>().ok()?;
    let pid = lines.next()?.trim().parse::<u32>().ok()?;
    if port == 0 || pid == 0 {
        None
    } else {
        Some(Endpoint { port, pid })
    }
}

#[cfg(debug_assertions)]
fn endpoint_path() -> PathBuf {
    env::temp_dir().join("aside-debug-control.endpoint")
}

#[cfg(debug_assertions)]
fn start_debug_listener(app: &AppHandle) {
    let Some(listener) = lock(&LISTENER).take() else {
        return;
    };
    let listener_app = app.clone();
    thread::spawn(move || accept_loop(listener_app, listener));
    flush_pending_command(app);
}

#[cfg(debug_assertions)]
fn accept_loop(app: AppHandle, listener: TcpListener) {
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let app = app.clone();
                thread::spawn(move || {
                    if let Err(error) = serve_client(&app, stream) {
                        eprintln!("debug control client failed: {error}");
                    }
                });
            }
            Err(error) => eprintln!("debug control accept failed: {error}"),
        }
    }
}

#[cfg(debug_assertions)]
fn serve_client(app: &AppHandle, mut stream: TcpStream) -> io::Result<()> {
    let _ = stream.set_nodelay(true);
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let reply = match read_command_line(&mut stream) {
        Ok(line) => match decode_line(&line) {
            Ok(command) => match dispatch(app, &command) {
                Ok(Perform::Done) => "ok".to_string(),
                Ok(Perform::Quit) => {
                    write_reply(&mut stream, "ok")?;
                    app.exit(0);
                    return Ok(());
                }
                Err(message) => error_reply(&message),
            },
            Err(message) => error_reply(&message),
        },
        Err(error) => error_reply(&error.to_string()),
    };
    write_reply(&mut stream, &reply)
}

#[cfg(debug_assertions)]
fn read_command_line(stream: &mut TcpStream) -> io::Result<String> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if line.len() >= COMMAND_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "command is too long",
            ));
        }
        match stream.read(&mut byte)? {
            0 => break,
            _ if byte[0] == b'\n' => break,
            _ if byte[0] == b'\r' => {}
            _ => line.push(byte[0]),
        }
    }
    String::from_utf8(line)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "command is not utf-8"))
}

#[cfg(debug_assertions)]
fn dispatch(app: &AppHandle, command: &Command) -> Result<Perform, String> {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let command = command.clone();
    let app_main = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(perform(&app_main, &command));
    })
    .map_err(|error| error.to_string())?;
    rx.recv_timeout(Duration::from_secs(60))
        .map_err(|_| "Aside did not answer.".to_string())?
}

#[cfg(debug_assertions)]
fn flush_pending_command(app: &AppHandle) {
    let Some(command) = lock(&PENDING).take() else {
        return;
    };
    if visit_trigger(&command).is_some() {
        let ready = app
            .try_state::<Runtime>()
            .map(|runtime| {
                let appearance = lock(&runtime.appearance);
                appearance.is_overlay_ready()
            })
            .unwrap_or(false);
        if !ready {
            *lock(&PENDING) = Some(command);
            return;
        }
    }
    match perform(app, &command) {
        Ok(Perform::Quit) => app.exit(0),
        Ok(Perform::Done) => {}
        Err(message) => eprintln!("debug control: {message}"),
    }
}

#[cfg(debug_assertions)]
fn exchange(mut stream: TcpStream, command: &Command) -> i32 {
    let _ = stream.set_nodelay(true);
    let line = match encode_line(command) {
        Ok(line) => line,
        Err(message) => {
            eprintln!("{message}");
            return 1;
        }
    };
    if stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .and_then(|_| stream.write_all(line.as_bytes()))
        .and_then(|_| stream.flush())
        .is_err()
    {
        eprintln!("Aside did not accept the command.");
        return 1;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    match read_command_line(&mut stream) {
        Ok(reply) if reply_ok(&reply) => {
            println!("{reply}");
            0
        }
        Ok(reply) if !reply.is_empty() => {
            println!("{reply}");
            1
        }
        _ => {
            eprintln!("Aside did not answer.");
            1
        }
    }
}

#[cfg(debug_assertions)]
fn write_reply(stream: &mut TcpStream, reply: &str) -> io::Result<()> {
    stream.write_all(reply.as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()
}

#[cfg(debug_assertions)]
fn error_reply(message: &str) -> String {
    format!("error {}", message.replace(['\n', '\r'], " "))
}

#[cfg(any(debug_assertions, test))]
fn reply_ok(reply: &str) -> bool {
    reply == "ok" || reply.starts_with("ok ")
}

#[cfg(debug_assertions)]
fn process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(windows)]
    {
        windows_process_alive(pid)
    }
    #[cfg(unix)]
    {
        unix_process_alive(pid)
    }
    #[cfg(not(any(windows, unix)))]
    {
        false
    }
}

#[cfg(all(debug_assertions, windows))]
fn windows_process_alive(pid: u32) -> bool {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const STILL_ACTIVE: u32 = 259;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
        fn GetExitCodeProcess(handle: *mut std::ffi::c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut code = 0;
        let ok = GetExitCodeProcess(handle, &mut code);
        CloseHandle(handle);
        ok != 0 && code == STILL_ACTIVE
    }
}

#[cfg(all(debug_assertions, unix))]
fn unix_process_alive(pid: u32) -> bool {
    process::Command::new("ps")
        .args(["-p", &pid.to_string()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

#[cfg(not(debug_assertions))]
const INSTANCE_NAME: &str = "Local\\com.saketh-chandra.aside";

#[cfg(any(not(debug_assertions), test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstanceClaim {
    Acquired,
    AlreadyRunning,
}

#[cfg(not(debug_assertions))]
fn ensure_single_instance() {
    if claim_named(INSTANCE_NAME) == InstanceClaim::AlreadyRunning {
        std::process::exit(0);
    }
}

#[cfg(any(not(debug_assertions), test))]
fn claim_named(name: &str) -> InstanceClaim {
    #[cfg(windows)]
    {
        claim_named_windows(name)
    }
    #[cfg(unix)]
    {
        claim_named_unix(name)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = name;
        InstanceClaim::Acquired
    }
}

#[cfg(all(any(not(debug_assertions), test), windows))]
fn claim_named_windows(name: &str) -> InstanceClaim {
    use std::sync::Mutex;

    const ERROR_ALREADY_EXISTS: u32 = 183;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            attributes: *mut std::ffi::c_void,
            initial_owner: i32,
            name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }

    static HELD: Mutex<Vec<usize>> = Mutex::new(Vec::new());

    let mut wide: Vec<u16> = name.encode_utf16().collect();
    wide.push(0);
    let handle = unsafe { CreateMutexW(std::ptr::null_mut(), 0, wide.as_ptr()) };
    if handle.is_null() {
        return InstanceClaim::Acquired;
    }
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_running {
        unsafe { CloseHandle(handle) };
        return InstanceClaim::AlreadyRunning;
    }
    HELD.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(handle as usize);
    InstanceClaim::Acquired
}

#[cfg(all(any(not(debug_assertions), test), unix))]
fn claim_named_unix(name: &str) -> InstanceClaim {
    use std::os::unix::io::AsRawFd;
    use std::sync::Mutex;

    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;

    #[link(name = "c")]
    extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }

    static HELD: Mutex<Vec<std::fs::File>> = Mutex::new(Vec::new());

    let path = std::env::temp_dir().join(name.replace(['\\', '/'], "-"));
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
    {
        Ok(file) => file,
        Err(_) => return InstanceClaim::Acquired,
    };
    if unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) } != 0 {
        return InstanceClaim::AlreadyRunning;
    }
    HELD.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(file);
    InstanceClaim::Acquired
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_visit_commands() {
        assert_eq!(parse_args(&[]).unwrap(), None);
        assert_eq!(
            parse_args(&["appearance".into()]).unwrap(),
            Some(Command::Appearance)
        );
        assert_eq!(
            parse_args(&["send-away".into()]).unwrap(),
            Some(Command::SendAway)
        );
        assert_eq!(
            parse_args(&["random".into()]).unwrap(),
            Some(Command::Random)
        );
        assert_eq!(
            parse_args(&["work-complete".into()]).unwrap(),
            Some(Command::WorkComplete)
        );
        assert_eq!(
            parse_args(&["break-complete".into()]).unwrap(),
            Some(Command::BreakComplete)
        );
        assert_eq!(parse_args(&["quit".into()]).unwrap(), Some(Command::Quit));
    }

    #[test]
    fn parses_an_import_folder() {
        let command = parse_args(&["import".into(), "Edge".into(), "Walker".into()])
            .unwrap()
            .unwrap();
        let Command::Import(path) = command else {
            panic!("expected an import command");
        };
        assert!(path.is_absolute());
        assert!(path.ends_with("Edge Walker"));
    }

    #[test]
    fn rejects_unknown_and_incomplete_commands() {
        let unknown = parse_args(&["dance".into()]).unwrap_err();
        assert!(unknown.contains("appearance"));
        assert!(unknown.contains("send-away"));
        assert!(parse_args(&["import".into()])
            .unwrap_err()
            .contains("folder"));
        assert!(parse_args(&["appearance".into(), "now".into()]).is_err());
    }

    #[test]
    fn protocol_lines_round_trip() {
        let commands = [
            Command::Appearance,
            Command::SendAway,
            Command::Random,
            Command::WorkComplete,
            Command::BreakComplete,
            Command::Quit,
            Command::Import(PathBuf::from(r"D:\Characters\Edge Walker")),
        ];
        for command in commands {
            let line = encode_line(&command).unwrap();
            assert!(line.ends_with('\n'));
            assert_eq!(decode_line(line.trim_end()), Ok(command));
        }
    }

    #[test]
    fn visit_commands_use_appearance_triggers() {
        assert_eq!(visit_trigger(&Command::Appearance), Some(TRIGGER_TRAY_TEST));
        assert_eq!(visit_trigger(&Command::Random), Some(TRIGGER_RANDOM));
        assert_eq!(
            visit_trigger(&Command::WorkComplete),
            Some(TRIGGER_WORK_COMPLETED)
        );
        assert_eq!(
            visit_trigger(&Command::BreakComplete),
            Some(TRIGGER_BREAK_COMPLETED)
        );
        assert_eq!(visit_trigger(&Command::SendAway), None);
        assert_eq!(visit_trigger(&Command::Quit), None);
        assert_eq!(visit_trigger(&Command::Import(PathBuf::from("x"))), None);
    }

    #[test]
    fn a_second_claim_does_not_start_another_instance() {
        let name = format!(
            "Local\\aside-single-instance-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        assert_eq!(claim_named(&name), InstanceClaim::Acquired);
        assert_eq!(claim_named(&name), InstanceClaim::AlreadyRunning);
    }

    #[test]
    fn ok_replies_stay_distinct_from_errors() {
        assert!(reply_ok("ok"));
        assert!(reply_ok("ok imported"));
        assert!(!reply_ok("error The overlay is not ready yet."));
        assert!(!reply_ok(""));
    }
}

//! The public `aside` command, plus the single-instance lock.
//!
//! A second interactive launch asks the running Aside to reveal its window
//! and then exits. A second launch with `--autostart` or `--no-onboarding`
//! exits quietly. A second launch with a command talks to the running Aside
//! over a local pipe and does not open another window. Commands that need
//! Aside start it when it is closed. `check` and `clips` run in the command
//! process. Debug visit names are not part of a release build.
//!
//! The running Aside always answers in JSON. The command process prints that
//! JSON for `--json`, and otherwise turns it into text: successes on stdout,
//! failures on stderr.

use std::{
    env,
    io::{self, Write},
    process::{self, Stdio},
    sync::{mpsc, Mutex},
    time::Duration,
};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{
    character::{self, AuthorCharacterInput, MutationResult, MutationStatus},
    cli::{self, command_name, Command, Outcome, PomodoroAction, Request},
    cli_text::{self, Style},
    ipc::{self, Reply},
    pomodoro::TRIGGER_TRAY_TEST,
    VisitReport,
};

#[cfg(any(debug_assertions, test))]
use crate::{
    pomodoro::{TRIGGER_BREAK_COMPLETED, TRIGGER_WORK_COMPLETED},
    random::TRIGGER_RANDOM,
};

const INSTANCE_NAME: &str = "Local\\com.saketh-chandra.aside";
const REVEAL_LINE: &str = "internal:reveal";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LaunchMode {
    Interactive,
    Autostart,
    Background,
}

enum Job {
    Ready(Outcome),
    Wait(mpsc::Receiver<VisitReport>),
    Quit,
}

pub fn prepare() {
    attach_parent_console();
    let args: Vec<String> = env::args().skip(1).collect();
    let invocation = cli::parse_invocation(&args);
    let json = invocation.json;
    match invocation.request {
        Err(error) => finish(error.outcome().value(), json),
        Ok(Request::Launch) => {
            if claim_named(INSTANCE_NAME) == InstanceClaim::AlreadyRunning {
                if !invocation.autostart && !invocation.no_onboarding {
                    let _ = ipc::request(&format!("{REVEAL_LINE}\n"), Duration::from_secs(3));
                }
                process::exit(0);
            }
        }
        Ok(Request::Help(topic)) => finish(cli::help_outcome(topic.as_deref()).value(), json),
        Ok(Request::Version) => finish(cli::version_outcome().value(), json),
        Ok(Request::Run(command)) => {
            if !cli::needs_app(&command) {
                finish(cli::perform_offline(&command).value(), json);
            }
            finish(deliver(&command), json);
        }
    }
}

pub(crate) fn install(app: &AppHandle) {
    let app = app.clone();
    let exiting = app.clone();
    ipc::serve(move || exiting.exit(0), move |line| answer(&app, &line));
}

fn deliver(command: &Command) -> Value {
    let name = command_name(command);
    let line = match cli::encode_line(command) {
        Ok(line) => line,
        Err(message) => return Outcome::fail(name, message).value(),
    };
    if !instance_running() && !spawn_app() {
        return Outcome::fail(name, "Aside did not start.").value();
    }
    match ipc::request(&line, Duration::from_secs(30)) {
        Ok(body) => serde_json::from_str::<Value>(&body)
            .ok()
            .filter(Value::is_object)
            .unwrap_or_else(|| Outcome::fail(name, "Aside sent an answer that is not JSON.").value()),
        Err(error) => Outcome::fail(name, error.to_string()).value(),
    }
}

fn finish(outcome: Value, json: bool) -> ! {
    let code = outcome
        .get("exitCode")
        .and_then(Value::as_i64)
        .unwrap_or(1) as i32;
    if json {
        emit(Stream::Out, &format!("{outcome}\n"));
    } else {
        let stream = if code == 0 { Stream::Out } else { Stream::Err };
        let style = Style::colored(use_color(stream));
        emit(stream, &cli_text::render(&outcome, &style));
    }
    process::exit(code);
}

fn answer(app: &AppHandle, line: &str) -> Reply {
    if line.trim() == REVEAL_LINE {
        let app_main = app.clone();
        let _ = app.run_on_main_thread(move || {
            crate::reveal_on_launch(&app_main);
        });
        return reply(Outcome::ok("reveal"), false);
    }
    let command = match cli::decode_line(line) {
        Ok(command) => command,
        Err(message) => return reply(Outcome::usage(message), false),
    };
    if !cli::needs_app(&command) {
        return reply(cli::perform_offline(&command), false);
    }
    match dispatch(app, &command) {
        Ok(Job::Ready(outcome)) => reply(outcome, false),
        Ok(Job::Wait(receiver)) => {
            let outcome = match receiver.recv_timeout(Duration::from_secs(3)) {
                Ok(report) => visit_outcome(command_name(&command), report),
                Err(_) => Outcome::fail(command_name(&command), "The Appearance did not report."),
            };
            reply(outcome, false)
        }
        Ok(Job::Quit) => reply(Outcome::ok("quit"), true),
        Err(message) => reply(Outcome::fail(command_name(&command), message), false),
    }
}

fn reply(outcome: Outcome, quit: bool) -> Reply {
    Reply {
        body: outcome.json(),
        quit,
    }
}

fn dispatch(app: &AppHandle, command: &Command) -> Result<Job, String> {
    let (tx, rx) = mpsc::sync_channel(1);
    let command = command.clone();
    let app_main = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(perform(&app_main, &command));
    })
    .map_err(|error| error.to_string())?;
    rx.recv_timeout(Duration::from_secs(60))
        .map_err(|_| "Aside did not answer.".to_string())?
}

fn perform(app: &AppHandle, command: &Command) -> Result<Job, String> {
    let job = match command {
        Command::Appearance { display } => {
            start_visit_on_display(app, "appearance", TRIGGER_TRAY_TEST, true, display.as_deref())?
        }
        Command::Displays => match crate::overlay::list_displays(app) {
            Ok(displays) => Job::Ready(Outcome::ok("displays").field("displays", displays)),
            Err(error) => Job::Ready(Outcome::fail("displays", error.to_string())),
        },
        Command::SendAway => Job::Ready(send_away(app)),
        Command::Import(path) => Job::Ready(mutation_outcome(
            "import",
            character::import_character(path.display().to_string(), app.clone()),
        )),
        Command::Quit => Job::Quit,
        Command::Pomodoro(action) => Job::Ready(pomodoro(app, *action)),
        Command::Snooze => {
            crate::snooze_appearances(app);
            Job::Ready(timer_outcome(app, "snooze", true, None))
        }
        Command::ResumeAppearances => {
            crate::resume_appearances(app);
            Job::Ready(timer_outcome(app, "resume-appearances", true, None))
        }
        Command::Reload {
            id,
            folder,
            confirm,
        } => Job::Ready(
            mutation_outcome(
                "reload",
                character::reload_character(
                    id.clone(),
                    folder.display().to_string(),
                    *confirm,
                    app.clone(),
                ),
            )
            .field("id", id),
        ),
        Command::Remove(id) => Job::Ready(
            mutation_outcome(
                "remove",
                character::remove_character(id.clone(), app.clone()),
            )
            .field("id", id),
        ),
        Command::Disable(id) => Job::Ready(enabled_outcome(app, "disable", id, false)),
        Command::Enable(id) => Job::Ready(enabled_outcome(app, "enable", id, true)),
        Command::Select(id) => {
            Job::Ready(match character::select_character(id.clone(), app.clone()) {
                Ok(inventory) => Outcome::ok("select")
                    .field("id", id)
                    .field("selectedId", inventory.selected_id),
                Err(message) => Outcome::fail("select", message),
            })
        }
        Command::Author(args) => Job::Ready(mutation_outcome(
            "author",
            character::author_character(
                AuthorCharacterInput {
                    source_glb: args.glb.display().to_string(),
                    display_name: args.name.clone(),
                    visit: args.visit.clone(),
                    idle: args.idle.clone(),
                    talk: args.talk.clone(),
                    entrance: args.entrance.clone(),
                    talk_plays: args.talk_plays,
                    entrance_plays: args.entrance_plays,
                    idle_plays: args.idle_plays,
                    confirm_replace: args.replace,
                },
                app.clone(),
            ),
        )),
        Command::SettingsGet => {
            let runtime = app.state::<crate::Runtime>();
            let settings = crate::lock(&runtime.settings).clone();
            Job::Ready(Outcome::ok("settings").field("settings", settings))
        }
        Command::SettingsSet { key, value } => Job::Ready(set_setting(app, key, value)),
        Command::CatalogList => {
            let runtime = app.state::<crate::Runtime>();
            let lines = crate::catalog::additions(&runtime.data_dir);
            Job::Ready(Outcome::ok("catalog").field("lines", lines))
        }
        Command::RecentVisits => {
            let runtime = app.state::<crate::Runtime>();
            let visits = crate::visits::list(&runtime.data_dir);
            Job::Ready(Outcome::ok("recent-visits").field("visits", visits))
        }
        Command::ReminderList => {
            let runtime = app.state::<crate::Runtime>();
            let reminders = crate::personal::views(&crate::lock(&runtime.personal));
            Job::Ready(Outcome::ok("reminder").field("reminders", reminders))
        }
        Command::ReminderAdd(input) => {
            let runtime = app.state::<crate::Runtime>();
            Job::Ready(
                reminder_outcome(
                    "reminder",
                    crate::personal::apply_add(&runtime, reminder_input(input, true)),
                )
                .field("action", "add"),
            )
        }
        Command::ReminderEdit { id, input } => {
            let runtime = app.state::<crate::Runtime>();
            let enabled = crate::personal::find(&crate::lock(&runtime.personal), id)
                .map(|reminder| reminder.enabled)
                .unwrap_or(true);
            Job::Ready(
                reminder_outcome(
                    "reminder",
                    crate::personal::apply_update(&runtime, id, reminder_input(input, enabled)),
                )
                .field("action", "edit"),
            )
        }
        Command::ReminderOn(id) => {
            let runtime = app.state::<crate::Runtime>();
            Job::Ready(
                reminder_outcome(
                    "reminder",
                    crate::personal::apply_enabled(&runtime, id, true),
                )
                .field("action", "on"),
            )
        }
        Command::ReminderOff(id) => {
            let runtime = app.state::<crate::Runtime>();
            Job::Ready(
                reminder_outcome(
                    "reminder",
                    crate::personal::apply_enabled(&runtime, id, false),
                )
                .field("action", "off"),
            )
        }
        Command::ReminderRemove(id) => {
            let runtime = app.state::<crate::Runtime>();
            Job::Ready(
                reminder_outcome(
                    "reminder",
                    crate::personal::apply_remove(&runtime, id),
                )
                .field("action", "remove"),
            )
        }
        Command::CatalogAdd {
            key,
            text,
            long_work,
        } => {
            let runtime = app.state::<crate::Runtime>();
            let result = crate::catalog::add_line(&runtime.data_dir, key, text, *long_work);
            drop(runtime);
            Job::Ready(match result {
                Ok(line) => Outcome::ok("catalog").field("line", line),
                Err(message) => Outcome::fail("catalog", message),
            })
        }
        Command::CatalogEdit {
            id,
            key,
            text,
            long_work,
        } => {
            let runtime = app.state::<crate::Runtime>();
            let result =
                crate::catalog::update_line(&runtime.data_dir, id, key, text, *long_work);
            drop(runtime);
            Job::Ready(match result {
                Ok(line) => Outcome::ok("catalog")
                    .field("action", "edit")
                    .field("line", line),
                Err(message) => Outcome::fail("catalog", message),
            })
        }
        Command::CatalogRemove(id) => {
            let runtime = app.state::<crate::Runtime>();
            let result = crate::catalog::remove_line(&runtime.data_dir, id);
            drop(runtime);
            Job::Ready(match result {
                Ok(line) => Outcome::ok("catalog")
                    .field("action", "remove")
                    .field("line", line),
                Err(message) => Outcome::fail("catalog", message),
            })
        }
        Command::DiagnosticLog => {
            Job::Ready(match crate::diag::export_diagnostic_log(app.clone()) {
                Ok(path) => Outcome::ok("diagnostic-log").field("path", path),
                Err(message) => Outcome::fail("diagnostic-log", message),
            })
        }
        Command::Check(_) | Command::Clips(_) | Command::SkillInstall(_) | Command::Help => {
            Job::Ready(cli::perform_offline(command))
        }
        #[cfg(any(debug_assertions, test))]
        Command::Random => start_visit(app, "random", TRIGGER_RANDOM, false)?,
        #[cfg(any(debug_assertions, test))]
        Command::WorkComplete => start_visit(app, "work-complete", TRIGGER_WORK_COMPLETED, false)?,
        #[cfg(any(debug_assertions, test))]
        Command::BreakComplete => {
            start_visit(app, "break-complete", TRIGGER_BREAK_COMPLETED, false)?
        }
    };
    Ok(job)
}

#[cfg(any(debug_assertions, test))]
fn start_visit(
    app: &AppHandle,
    name: &str,
    trigger: &str,
    block_when_snoozed: bool,
) -> Result<Job, String> {
    start_visit_on_display(app, name, trigger, block_when_snoozed, None)
}

fn start_visit_on_display(
    app: &AppHandle,
    name: &str,
    trigger: &str,
    block_when_snoozed: bool,
    display_override: Option<&str>,
) -> Result<Job, String> {
    if block_when_snoozed && crate::timer_snapshot(app).snoozed {
        crate::record_dropped_for_snooze(app, trigger);
        return Ok(Job::Ready(
            Outcome::ok(name)
                .exit(1)
                .field("visit", "blocked")
                .field("reason", "snooze"),
        ));
    }
    let idle = {
        let runtime = app.state::<crate::Runtime>();
        let idle = crate::lock(&runtime.appearance).is_idle();
        idle
    };
    if !idle {
        return Ok(Job::Ready(Outcome::fail(
            name,
            "An Appearance is already in progress.",
        )));
    }
    if let Some(selector) = display_override {
        let displays = crate::overlay::list_displays(app).map_err(|e| e.to_string())?;
        if let Err(message) = crate::overlay::resolve_cli_display(&displays, selector) {
            return Ok(Job::Ready(Outcome::fail(name, message)));
        }
    }
    let (tx, rx) = mpsc::sync_channel(1);
    crate::begin_visit_wait(app, tx);
    match crate::start_appearance_on_display(app, trigger, display_override) {
        Ok(true) => return Ok(Job::Wait(rx)),
        Ok(false) => {}
        Err(message) => {
            return Ok(Job::Ready(Outcome::fail(name, message)));
        }
    }
    let outcome = match rx.try_recv() {
        Ok(report) => visit_outcome(name, report),
        Err(_) => Outcome::fail(name, "The Appearance did not start."),
    };
    Ok(Job::Ready(outcome))
}

fn visit_outcome(name: &str, report: VisitReport) -> Outcome {
    match report {
        VisitReport::Appeared => Outcome::ok(name).field("visit", "appeared"),
        VisitReport::Missed => Outcome::ok(name).exit(1).field("visit", "missed"),
    }
}

fn send_away(app: &AppHandle) -> Outcome {
    let presenting = {
        let runtime = app.state::<crate::Runtime>();
        let presenting = crate::lock(&runtime.appearance).is_presenting();
        presenting
    };
    crate::send_away(app);
    if presenting {
        Outcome::ok("send-away")
    } else {
        Outcome::fail("send-away", "No Appearance is in progress.")
    }
}

fn pomodoro(app: &AppHandle, action: PomodoroAction) -> Outcome {
    match action {
        PomodoroAction::Start => {
            let started = crate::start_timer(app);
            timer_outcome(
                app,
                "pomodoro",
                started,
                (!started).then_some("The timer is already running."),
            )
            .field("action", "start")
        }
        PomodoroAction::Pause => {
            let paused = crate::pause_timer(app);
            timer_outcome(
                app,
                "pomodoro",
                paused,
                (!paused).then_some("The timer is not running."),
            )
            .field("action", "pause")
        }
        PomodoroAction::Reset => {
            crate::reset_timer(app);
            timer_outcome(app, "pomodoro", true, None).field("action", "reset")
        }
    }
}

fn timer_outcome(app: &AppHandle, command: &str, ok: bool, message: Option<&str>) -> Outcome {
    let timer = crate::timer_snapshot(app);
    let outcome = if ok {
        Outcome::ok(command)
    } else {
        Outcome::fail(command, message.unwrap_or("The timer did not change."))
    };
    outcome.field("timer", timer)
}

fn reminder_input(
    input: &cli::ReminderCliInput,
    enabled: bool,
) -> crate::personal::PersonalReminderInput {
    crate::personal::PersonalReminderInput {
        text: input.text.clone(),
        hour: input.hour,
        minute: input.minute,
        repeat: input.repeat.clone(),
        show_during_work: input.show_during_work,
        enabled,
    }
}

fn reminder_outcome(
    command: &str,
    result: Result<crate::personal::PersonalReminderView, crate::personal::FieldError>,
) -> Outcome {
    match result {
        Ok(reminder) => Outcome::ok(command).field("reminder", reminder),
        Err(error) => Outcome::fail(command, error.message).field("field", error.field),
    }
}

fn set_setting(app: &AppHandle, key: &str, value: &str) -> Outcome {
    let resolved_value = if key == "display" {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            trimmed.to_string()
        } else {
            let displays = match crate::overlay::list_displays(app) {
                Ok(displays) => displays,
                Err(error) => return Outcome::fail("settings", error.to_string()),
            };
            match crate::overlay::resolve_cli_display(&displays, trimmed) {
                Ok(display) => display.key.clone(),
                Err(message) => return Outcome::fail("settings", message),
            }
        }
    } else {
        value.to_string()
    };
    let runtime = app.state::<crate::Runtime>();
    let current = crate::lock(&runtime.settings).clone();
    drop(runtime);
    match current.with_field(key, &resolved_value) {
        Ok(settings) => {
            crate::apply_settings(app, settings.clone());
            Outcome::ok("settings")
                .field("changed", key)
                .field("settings", settings)
        }
        Err(message) => Outcome::fail("settings", message),
    }
}

fn enabled_outcome(app: &AppHandle, command: &str, id: &str, enabled: bool) -> Outcome {
    match character::set_character_enabled(id.to_string(), enabled, app.clone()) {
        Ok(inventory) => Outcome::ok(command)
            .field("id", id)
            .field("selectedId", inventory.selected_id),
        Err(message) => Outcome::fail(command, message),
    }
}

fn mutation_outcome(command: &str, result: MutationResult) -> Outcome {
    let ok = matches!(
        result.status,
        MutationStatus::Applied | MutationStatus::Waiting
    );
    let mut outcome = if ok {
        Outcome::ok(command)
    } else {
        Outcome::fail(command, cli::diagnostics_message(&result.diagnostics))
    };
    outcome = outcome
        .field("status", &result.status)
        .field("diagnostics", &result.diagnostics)
        .field("selectedId", result.inventory.selected_id);
    outcome
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stream {
    Out,
    Err,
}

fn emit(stream: Stream, text: &str) {
    #[cfg(windows)]
    {
        if write_console(stream, text) {
            return;
        }
    }
    let _ = match stream {
        Stream::Out => {
            let mut out = io::stdout();
            out.write_all(text.as_bytes()).and_then(|_| out.flush())
        }
        Stream::Err => {
            let mut err = io::stderr();
            err.write_all(text.as_bytes()).and_then(|_| err.flush())
        }
    };
}

/// `FORCE_COLOR` turns colour on even through a pipe, such as Git Bash's
/// terminal. Otherwise `NO_COLOR` turns it off, and only a console gets it.
fn use_color(stream: Stream) -> bool {
    let set = |name: &str| env::var(name).ok().filter(|value| !value.is_empty());
    let forced = set("FORCE_COLOR").is_some_and(|value| value != "0" && value != "false");
    let console = console_color(stream);
    forced || (set("NO_COLOR").is_none() && console)
}

#[cfg(unix)]
fn console_color(stream: Stream) -> bool {
    use std::io::IsTerminal;
    let terminal = match stream {
        Stream::Out => io::stdout().is_terminal(),
        Stream::Err => io::stderr().is_terminal(),
    };
    terminal && env::var("TERM").map_or(true, |term| term != "dumb")
}

#[cfg(not(any(windows, unix)))]
fn console_color(_stream: Stream) -> bool {
    false
}

pub(crate) fn launch_mode() -> LaunchMode {
    let args: Vec<String> = env::args().skip(1).collect();
    launch_mode_from(&cli::parse_invocation(&args))
}

pub(crate) fn launch_display_override() -> Option<String> {
    let args: Vec<String> = env::args().skip(1).collect();
    cli::parse_invocation(&args).display
}

fn launch_mode_from(invocation: &cli::Invocation) -> LaunchMode {
    if invocation.no_onboarding {
        LaunchMode::Background
    } else if invocation.autostart {
        LaunchMode::Autostart
    } else {
        LaunchMode::Interactive
    }
}

pub(crate) fn should_open_settings_on_launch(mode: LaunchMode, start_hidden: bool) -> bool {
    match mode {
        LaunchMode::Interactive => true,
        LaunchMode::Autostart => !start_hidden,
        LaunchMode::Background => false,
    }
}

fn spawn_app() -> bool {
    let Ok(exe) = env::current_exe() else {
        return false;
    };
    let mut command = process::Command::new(exe);
    command
        .arg("--no-onboarding")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            unsafe { setsid() };
            Ok(())
        });
    }
    command.spawn().is_ok()
}

#[cfg(unix)]
extern "C" {
    fn setsid() -> i32;
}

fn instance_running() -> bool {
    #[cfg(windows)]
    {
        windows_instance_running()
    }
    #[cfg(unix)]
    {
        unix_instance_running()
    }
    #[cfg(not(any(windows, unix)))]
    {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstanceClaim {
    Acquired,
    AlreadyRunning,
}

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

#[cfg(windows)]
type Handle = *mut std::ffi::c_void;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetStdHandle(kind: u32) -> Handle;
    fn GetFileType(handle: Handle) -> u32;
    fn AttachConsole(pid: u32) -> i32;
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: Handle,
        disposition: u32,
        flags: u32,
        template: Handle,
    ) -> Handle;
    fn GetConsoleMode(handle: Handle, mode: *mut u32) -> i32;
    fn SetConsoleMode(handle: Handle, mode: u32) -> i32;
    fn WriteConsoleW(
        handle: Handle,
        buffer: *const u16,
        len: u32,
        written: *mut u32,
        reserved: Handle,
    ) -> i32;
    fn WriteFile(
        handle: Handle,
        buffer: *const u8,
        len: u32,
        written: *mut u32,
        overlapped: Handle,
    ) -> i32;
}

/// The windowed `aside.exe` has no console of its own. It writes to the
/// handles it inherited, or else to the console of the shell that ran it.
#[cfg(windows)]
fn attach_parent_console() {
    const STD_OUTPUT_HANDLE: u32 = 0xFFFF_FFF5;
    const STD_ERROR_HANDLE: u32 = 0xFFFF_FFF4;
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;
    const FILE_TYPE_UNKNOWN: u32 = 0;
    const INVALID: isize = -1;

    fn usable(handle: Handle) -> Option<Handle> {
        let ok = !handle.is_null()
            && handle as isize != INVALID
            && unsafe { GetFileType(handle) } != FILE_TYPE_UNKNOWN;
        ok.then_some(handle)
    }

    // Reading the console mode needs GENERIC_READ as well as GENERIC_WRITE.
    fn console() -> Option<Handle> {
        let name: Vec<u16> = "CONOUT$".encode_utf16().chain(std::iter::once(0)).collect();
        usable(unsafe {
            CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        })
    }

    let out = usable(unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }).or_else(|| {
        (unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0)
            .then(console)
            .flatten()
    });
    let err = usable(unsafe { GetStdHandle(STD_ERROR_HANDLE) })
        .or_else(console)
        .or(out);
    let mut console = CONSOLE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *console = [out.map(|h| h as usize), err.map(|h| h as usize)];
}

#[cfg(not(windows))]
fn attach_parent_console() {}

#[cfg(windows)]
static CONSOLE: Mutex<[Option<usize>; 2]> = Mutex::new([None, None]);

#[cfg(windows)]
fn console_handle(stream: Stream) -> Option<Handle> {
    let console = CONSOLE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    console[stream as usize].map(|handle| handle as Handle)
}

#[cfg(windows)]
fn console_mode(handle: Handle) -> Option<u32> {
    let mut mode = 0u32;
    (unsafe { GetConsoleMode(handle, &mut mode) } != 0).then_some(mode)
}

#[cfg(windows)]
fn console_color(stream: Stream) -> bool {
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    let Some(handle) = console_handle(stream) else {
        return false;
    };
    let Some(mode) = console_mode(handle) else {
        return false;
    };
    mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0
        || unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) } != 0
}

/// A console gets UTF-16, so names outside the console code page still show.
#[cfg(windows)]
fn write_console(stream: Stream, text: &str) -> bool {
    let Some(handle) = console_handle(stream) else {
        return false;
    };
    let mut written = 0u32;
    if console_mode(handle).is_some() {
        let wide: Vec<u16> = text.encode_utf16().collect();
        return unsafe {
            WriteConsoleW(
                handle,
                wide.as_ptr(),
                wide.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        } != 0;
    }
    unsafe {
        WriteFile(
            handle,
            text.as_ptr(),
            text.len() as u32,
            &mut written,
            std::ptr::null_mut(),
        ) != 0
    }
}

#[cfg(windows)]
fn windows_instance_running() -> bool {
    const SYNCHRONIZE: u32 = 0x0010_0000;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenMutexW(access: u32, inherit: i32, name: *const u16) -> *mut std::ffi::c_void;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }

    let mut wide: Vec<u16> = INSTANCE_NAME.encode_utf16().collect();
    wide.push(0);
    let handle = unsafe { OpenMutexW(SYNCHRONIZE, 0, wide.as_ptr()) };
    if handle.is_null() {
        return false;
    }
    unsafe { CloseHandle(handle) };
    true
}

#[cfg(windows)]
fn claim_named_windows(name: &str) -> InstanceClaim {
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

#[cfg(unix)]
fn unix_instance_running() -> bool {
    use std::os::unix::io::AsRawFd;

    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;
    const LOCK_UN: i32 = 8;

    #[link(name = "c")]
    extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }

    let path = std::env::temp_dir().join(INSTANCE_NAME.replace(['\\', '/'], "-"));
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
    {
        Ok(file) => file,
        Err(_) => return false,
    };
    let held_by_other = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) } != 0;
    if !held_by_other {
        unsafe { flock(file.as_raw_fd(), LOCK_UN) };
    }
    held_by_other
}

#[cfg(unix)]
fn claim_named_unix(name: &str) -> InstanceClaim {
    use std::os::unix::io::AsRawFd;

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
    fn launch_mode_controls_settings_window() {
        assert!(should_open_settings_on_launch(LaunchMode::Interactive, true));
        assert!(should_open_settings_on_launch(LaunchMode::Interactive, false));
        assert!(!should_open_settings_on_launch(LaunchMode::Autostart, true));
        assert!(should_open_settings_on_launch(LaunchMode::Autostart, false));
        assert!(!should_open_settings_on_launch(LaunchMode::Background, true));
        assert!(!should_open_settings_on_launch(LaunchMode::Background, false));
    }

    #[test]
    fn launch_mode_from_flags() {
        let parse = |args: &[&str]| {
            cli::parse_invocation(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        };
        assert_eq!(launch_mode_from(&parse(&[])), LaunchMode::Interactive);
        assert_eq!(
            launch_mode_from(&parse(&["--autostart"])),
            LaunchMode::Autostart
        );
        assert_eq!(
            launch_mode_from(&parse(&["--no-onboarding"])),
            LaunchMode::Background
        );
        assert_eq!(
            launch_mode_from(&parse(&["--autostart", "--no-onboarding"])),
            LaunchMode::Background
        );
    }
}

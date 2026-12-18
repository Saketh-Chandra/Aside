//! Same-user local command pipe. This is not a network listener.
//!
//! Windows uses a named pipe that rejects remote clients. Unix uses a socket
//! in the temp directory, limited to the current user.

use std::{
    io::{self, Read, Write},
    time::Duration,
};

const LIMIT: usize = 64 * 1024;

pub struct Reply {
    pub body: String,
    pub quit: bool,
}

pub fn serve<F, Q>(on_quit: Q, handler: F)
where
    F: Fn(String) -> Reply + Send + 'static,
    Q: Fn() + Send + 'static,
{
    std::thread::spawn(move || {
        while let Ok(mut stream) = platform::accept() {
            let reply = match read_line(&mut stream, LIMIT) {
                Ok(line) => handler(line),
                Err(error) => Reply {
                    body: format!("{error}\n"),
                    quit: false,
                },
            };
            let mut body = reply.body;
            if !body.ends_with('\n') {
                body.push('\n');
            }
            if stream
                .write_all(body.as_bytes())
                .and_then(|_| stream.flush())
                .is_err()
            {
                continue;
            }
            if reply.quit {
                on_quit();
                break;
            }
        }
    });
}

pub fn request(line: &str, wait: Duration) -> Result<String, RequestError> {
    let started = std::time::Instant::now();
    loop {
        match platform::exchange(line) {
            Ok(reply) => return Ok(reply),
            Err(RequestError::Absent) if started.elapsed() < wait => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(RequestError::Busy) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => return Err(error),
        }
    }
}

#[derive(Debug)]
pub enum RequestError {
    Absent,
    Busy,
    Empty,
    Io(io::Error),
}

impl std::fmt::Display for RequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Absent | Self::Empty => write!(f, "Aside did not answer."),
            Self::Busy => write!(f, "Aside is busy."),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

pub fn read_line(reader: &mut impl Read, limit: usize) -> io::Result<String> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        if line.len() >= limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "command is too long",
            ));
        }
        match reader.read(&mut byte)? {
            0 => break,
            _ if byte[0] == b'\n' => break,
            _ if byte[0] == b'\r' => {}
            _ => line.push(byte[0]),
        }
    }
    String::from_utf8(line)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "command is not utf-8"))
}

#[cfg(windows)]
mod platform {
    use std::{
        ffi::c_void,
        fs::File,
        io::{self, Write},
        os::windows::io::FromRawHandle,
        ptr::null_mut,
    };

    use super::{read_line, RequestError, LIMIT};

    const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
    const PIPE_TYPE_BYTE: u32 = 0;
    const PIPE_READMODE_BYTE: u32 = 0;
    const PIPE_WAIT: u32 = 0;
    const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x0000_0008;
    const PIPE_UNLIMITED_INSTANCES: u32 = 255;
    const ERROR_PIPE_CONNECTED: u32 = 535;
    const ERROR_PIPE_BUSY: u32 = 231;
    const ERROR_FILE_NOT_FOUND: u32 = 2;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;
    const INVALID: isize = -1;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateNamedPipeW(
            name: *const u16,
            open_mode: u32,
            pipe_mode: u32,
            max_instances: u32,
            out_buffer: u32,
            in_buffer: u32,
            default_timeout: u32,
            security: *mut c_void,
        ) -> *mut c_void;
        fn ConnectNamedPipe(pipe: *mut c_void, overlapped: *mut c_void) -> i32;
        fn CreateFileW(
            name: *const u16,
            access: u32,
            share: u32,
            security: *mut c_void,
            disposition: u32,
            flags: u32,
            template: *mut c_void,
        ) -> *mut c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    fn pipe_name() -> Vec<u16> {
        "\\\\.\\pipe\\com.saketh-chandra.aside"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn accept() -> io::Result<File> {
        let name = pipe_name();
        let handle = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                64 * 1024,
                64 * 1024,
                0,
                null_mut(),
            )
        };
        if handle.is_null() || handle as isize == INVALID {
            return Err(io::Error::last_os_error());
        }
        let connected = unsafe { ConnectNamedPipe(handle, null_mut()) };
        if connected == 0 && unsafe { GetLastError() } != ERROR_PIPE_CONNECTED {
            let error = io::Error::last_os_error();
            unsafe { CloseHandle(handle) };
            return Err(error);
        }
        Ok(unsafe { File::from_raw_handle(handle as _) })
    }

    pub fn exchange(line: &str) -> Result<String, RequestError> {
        let name = pipe_name();
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null_mut(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if handle.is_null() || handle as isize == INVALID {
            return match unsafe { GetLastError() } {
                ERROR_FILE_NOT_FOUND => Err(RequestError::Absent),
                ERROR_PIPE_BUSY => Err(RequestError::Busy),
                _ => Err(RequestError::Io(io::Error::last_os_error())),
            };
        }
        let mut file = unsafe { File::from_raw_handle(handle as _) };
        file.write_all(line.as_bytes())
            .and_then(|_| file.flush())
            .map_err(RequestError::Io)?;
        let reply = read_line(&mut file, LIMIT).map_err(RequestError::Io)?;
        if reply.is_empty() {
            Err(RequestError::Empty)
        } else {
            Ok(reply)
        }
    }
}

#[cfg(unix)]
mod platform {
    use std::{
        env, fs,
        io::{self, ErrorKind, Write},
        os::unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
        sync::Mutex,
        time::Duration,
    };

    use super::{read_line, RequestError, LIMIT};

    fn socket_path() -> std::path::PathBuf {
        env::temp_dir().join("com.saketh-chandra.aside.sock")
    }

    static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

    pub fn accept() -> io::Result<UnixStream> {
        let mut slot = LISTENER
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if slot.is_none() {
            let path = socket_path();
            if path.exists() {
                let _ = fs::remove_file(&path);
            }
            let listener = UnixListener::bind(&path)?;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
            *slot = Some(listener);
        }
        let listener = slot.as_ref().expect("listener");
        let (stream, _) = listener.accept()?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
        Ok(stream)
    }

    pub fn exchange(line: &str) -> Result<String, RequestError> {
        let mut stream = match UnixStream::connect(socket_path()) {
            Ok(stream) => stream,
            Err(error) if error.kind() == ErrorKind::NotFound => return Err(RequestError::Absent),
            Err(error) if error.kind() == ErrorKind::ConnectionRefused => {
                let _ = fs::remove_file(socket_path());
                return Err(RequestError::Absent);
            }
            Err(error) => return Err(RequestError::Io(error)),
        };
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        stream
            .write_all(line.as_bytes())
            .and_then(|_| stream.flush())
            .map_err(RequestError::Io)?;
        let reply = read_line(&mut stream, LIMIT).map_err(RequestError::Io)?;
        if reply.is_empty() {
            Err(RequestError::Empty)
        } else {
            Ok(reply)
        }
    }
}

#[cfg(not(any(windows, unix)))]
mod platform {
    use std::io::{self, Read, Write};

    use super::RequestError;

    pub fn accept() -> io::Result<std::fs::File> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "this platform has no local command pipe",
        ))
    }

    pub fn exchange(_line: &str) -> Result<String, RequestError> {
        Err(RequestError::Absent)
    }
}

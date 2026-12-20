//! Single-instance control channel.
//!
//! Unix: sockets in a private directory (`0700`, owned by the user) under
//! `XDG_RUNTIME_DIR`, or under the temp dir when that is unset, so other
//! users can neither connect nor squat the name. Windows: a per-user named
//! pipe (`\\.\pipe\tecloid-slint-shell-<sid>`, or `\\.\pipe\<TECLOID_PIPE>`)
//! created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`,
//! and a protected DACL granting access only to the current user SID.
//! Each request is one JSON line; the reply is `queued` or `error: …`.
//! `queued` means the command reached the UI queue, not that a window is
//! ready for input.

use crate::command::{Command, Dispatch, Endpoint, Source};
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(unix)]
use std::path::PathBuf;
use std::{
    io::{BufRead, BufReader, Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Name of the per-user runtime directories and of the tray item. Kept
/// from the shell's former name so running instances still find each other.
pub const RUNTIME_NAME: &str = "tecloid-slint-shell";

/// Socket file name of the settings process.
#[cfg(unix)]
pub const DEFAULT_SOCKET: &str = "tecloid-slint-shell.sock";

/// Upper bound of one request line; a request is a short JSON object.
const MAX_REQUEST_BYTES: u64 = 4 * 1024 * 1024;
/// Upper bound of the server's reply line (`queued` or an error).
const MAX_REPLY_BYTES: u64 = 4096;
/// How often the nonblocking listener checks for a connection or a stop.
#[cfg(unix)]
const ACCEPT_POLL: Duration = Duration::from_millis(20);
/// Read/write timeout of an accepted request.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(1);
/// Read/write timeout of a client waiting for the reply.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(2);
/// A duplicate launch can arrive before the primary instance has initialized its UI.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);
#[cfg(unix)]
type Connection = UnixStream;

/// Bound the entire request, including a client that keeps trickling bytes.
#[cfg(unix)]
struct RequestReader<'a> {
    stream: &'a Connection,
    deadline: Instant,
    stopped: &'a AtomicBool,
}

#[cfg(unix)]
impl Read for RequestReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        loop {
            if self.stopped.load(Ordering::Acquire) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::ConnectionAborted,
                    "IPC server stopped",
                ));
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "IPC request deadline exceeded",
                ));
            }
            self.stream
                .set_read_timeout(Some(remaining.min(ACCEPT_POLL)))?;
            match self.stream.read(buf) {
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                result => return result,
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Request {
    #[serde(default)]
    source: Option<String>,
    /// Trigger time as UNIX nanoseconds, so latency metrics include IPC.
    #[serde(default)]
    trigger_ns: Option<u128>,
    command: String,
    token: Option<String>,
}

/// Private directory holding the sockets; created `0700` when missing and
/// rejected when another user owns it or others can access it.
#[cfg(unix)]
pub fn socket_dir() -> std::io::Result<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    let uid = unsafe { libc::getuid() };
    let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(runtime) => PathBuf::from(runtime).join(RUNTIME_NAME),
        None => std::env::temp_dir().join(format!("{RUNTIME_NAME}-{uid}")),
    };
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let meta = std::fs::symlink_metadata(&dir)?;
    if !meta.is_dir() || meta.uid() != uid || meta.permissions().mode() & 0o077 != 0 {
        return Err(std::io::Error::other(format!(
            "{} is not a private directory of this user",
            dir.display()
        )));
    }
    Ok(dir)
}

/// Path of socket `name` (a bare file name) in [`socket_dir`].
#[cfg(unix)]
pub fn socket_path(name: &str) -> std::io::Result<PathBuf> {
    if name.is_empty() || name.contains('/') {
        return Err(std::io::Error::other(format!(
            "invalid socket name {name:?}"
        )));
    }
    Ok(socket_dir()?.join(name))
}

#[cfg(unix)]
fn own_socket() -> std::io::Result<PathBuf> {
    socket_path(&std::env::var(crate::env::SOCKET).unwrap_or_else(|_| DEFAULT_SOCKET.into()))
}

#[cfg(windows)]
mod win_pipe {
    use std::ffi::OsStr;
    use std::io::{self, Read, Write};
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_BROKEN_PIPE, ERROR_FILE_NOT_FOUND,
        ERROR_IO_PENDING, ERROR_MORE_DATA, ERROR_NO_DATA, ERROR_OPERATION_ABORTED, ERROR_PIPE_BUSY,
        ERROR_PIPE_CONNECTED, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, INVALID_HANDLE_VALUE,
        LocalFree, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        SDDL_REVISION_1,
    };
    use windows::Win32::Security::{
        GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
        TokenUser,
    };
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE,
        OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
    };
    use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT, WaitNamedPipeW,
    };
    use windows::Win32::System::Threading::{
        CreateEventW, GetCurrentProcess, INFINITE, OpenProcessToken, ResetEvent, SetEvent,
        WaitForMultipleObjects, WaitForSingleObject,
    };
    use windows::core::{PCWSTR, PWSTR};

    const PIPE_BUFFER_SIZE: u32 = 64 * 1024;

    pub struct OwnedHandle(HANDLE);

    // SAFETY: Win32 pipe and event handles are kernel objects safe to send across threads.
    unsafe impl Send for OwnedHandle {}
    unsafe impl Sync for OwnedHandle {}

    impl OwnedHandle {
        pub fn raw(&self) -> HANDLE {
            self.0
        }
    }

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: `self.0` is an owned valid handle.
                let _ = unsafe { CloseHandle(self.0) };
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn create_event(manual_reset: bool) -> io::Result<OwnedHandle> {
        // SAFETY: creating an unnamed event with default security.
        let handle =
            unsafe { CreateEventW(None, manual_reset, false, None) }.map_err(io::Error::from)?;
        Ok(OwnedHandle(handle))
    }

    pub fn create_io_event() -> io::Result<OwnedHandle> {
        create_event(true)
    }

    pub fn create_stop_event() -> io::Result<OwnedHandle> {
        create_event(true)
    }

    fn win32_code(error: &windows::core::Error) -> Option<u32> {
        let hresult = error.code().0 as u32;
        (hresult >> 16 == 0x8007).then_some(hresult & 0xFFFF)
    }

    pub fn is_client_disconnect(error: &io::Error) -> bool {
        error.kind() == io::ErrorKind::BrokenPipe
            || matches!(
                error.raw_os_error(),
                Some(code) if code == ERROR_BROKEN_PIPE.0 as i32 || code == ERROR_NO_DATA.0 as i32
            )
    }

    pub fn signal_event(event: &OwnedHandle) {
        // SAFETY: `event` is a valid event handle.
        let _ = unsafe { SetEvent(event.raw()) };
    }

    fn current_user_sid() -> io::Result<String> {
        let mut token = HANDLE::default();
        // SAFETY: querying the current process token for `TOKEN_QUERY`.
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }
            .map_err(io::Error::from)?;
        let _token = OwnedHandle(token);

        let mut needed = 0u32;
        // SAFETY: first call probes required buffer size.
        let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut needed) };
        if needed == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buffer = vec![0u8; needed as usize];
        // SAFETY: buffer has `needed` bytes for `TOKEN_USER`.
        unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buffer.as_mut_ptr().cast()),
                needed,
                &mut needed,
            )
        }
        .map_err(io::Error::from)?;

        // SAFETY: buffer is populated with a valid `TOKEN_USER`.
        let user = unsafe { &*(buffer.as_ptr().cast::<TOKEN_USER>()) };
        let mut sid_str = PWSTR::null();
        // SAFETY: `user.User.Sid` is valid for the lifetime of `buffer`.
        unsafe { ConvertSidToStringSidW(user.User.Sid, &mut sid_str) }.map_err(io::Error::from)?;
        // SAFETY: `sid_str` is a NUL-terminated UTF-16 string allocated by Windows.
        let result = unsafe { sid_str.to_string() }
            .map_err(|error| io::Error::other(format!("decode user SID: {error}")));
        // SAFETY: `sid_str` was allocated by `ConvertSidToStringSidW`.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sid_str.0.cast())));
        }
        result
    }

    pub fn pipe_path(name: &str) -> io::Result<String> {
        if name.is_empty() || name.contains('\\') || name.contains('/') {
            return Err(io::Error::other(format!("invalid pipe name {name:?}")));
        }
        Ok(format!(r"\\.\pipe\{name}"))
    }

    pub fn own_pipe() -> io::Result<String> {
        if let Ok(name) = std::env::var(crate::env::PIPE) {
            return pipe_path(&name);
        }
        let sid = current_user_sid()?;
        pipe_path(&format!("{}-{sid}", super::RUNTIME_NAME))
    }

    /// Create the single-instance named pipe with a user-only protected DACL.
    pub fn create_server_pipe(path: &str) -> io::Result<OwnedHandle> {
        let sid = current_user_sid()?;
        let sddl = to_wide(&format!("D:P(A;;GA;;;{sid})"));
        let mut sd = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `sddl` is a valid NUL-terminated SDDL string.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut sd,
                None,
            )
        }
        .map_err(io::Error::from)?;

        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };
        let wide_path = to_wide(path);
        // SAFETY: `wide_path` and `sa` are valid for the duration of the call.
        let handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(wide_path.as_ptr()),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                PIPE_BUFFER_SIZE,
                PIPE_BUFFER_SIZE,
                0,
                Some(&sa),
            )
        };
        // Capture `GetLastError()` before `LocalFree` can overwrite it.
        let last_error = (handle == INVALID_HANDLE_VALUE).then(io::Error::last_os_error);
        // SAFETY: `sd.0` was allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sd.0)));
        }

        if let Some(error) = last_error {
            if matches!(
                error.raw_os_error(),
                Some(code) if code == ERROR_ACCESS_DENIED.0 as i32 || code == ERROR_PIPE_BUSY.0 as i32
            ) {
                return Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    "tecloid is already running",
                ));
            }
            return Err(error);
        }
        Ok(OwnedHandle(handle))
    }

    pub fn connect_server(
        pipe: &OwnedHandle,
        io_event: &OwnedHandle,
        stop_event: &OwnedHandle,
    ) -> io::Result<bool> {
        // SAFETY: resetting event before starting overlapped `ConnectNamedPipe`.
        unsafe { ResetEvent(io_event.raw()) }.map_err(io::Error::from)?;
        let mut overlapped = OVERLAPPED {
            hEvent: io_event.raw(),
            ..Default::default()
        };
        // SAFETY: `pipe` and `overlapped` are valid; `overlapped` lives until I/O completes or is cancelled.
        let result = unsafe { ConnectNamedPipe(pipe.raw(), Some(&mut overlapped)) };
        match result {
            Ok(()) => return Ok(true),
            Err(error) => {
                let code = win32_code(&error);
                if code == Some(ERROR_PIPE_CONNECTED.0) {
                    return Ok(true);
                }
                if code != Some(ERROR_IO_PENDING.0) {
                    return Err(io::Error::from(error));
                }
            }
        }
        let handles = [io_event.raw(), stop_event.raw()];
        // SAFETY: both handles are valid event handles.
        let wait = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        if wait == WAIT_OBJECT_0 {
            let mut transferred = 0u32;
            // SAFETY: overlapped operation has completed.
            unsafe { GetOverlappedResult(pipe.raw(), &overlapped, &mut transferred, false) }
                .map_err(io::Error::from)?;
            Ok(true)
        } else {
            // SAFETY: cancel pending overlapped `ConnectNamedPipe` before dropping `overlapped`.
            unsafe {
                let _ = CancelIoEx(pipe.raw(), Some(&overlapped));
                let mut transferred = 0u32;
                let _ = GetOverlappedResult(pipe.raw(), &overlapped, &mut transferred, true);
            }
            Ok(false)
        }
    }

    pub fn disconnect_server(pipe: &OwnedHandle) {
        // SAFETY: `pipe` is a valid server pipe handle.
        unsafe {
            let _ = DisconnectNamedPipe(pipe.raw());
        }
    }

    /// Wait for the client to close after reading the reply (bounded by `deadline`
    /// and `stop_event`), then disconnect the pipe instance.
    pub fn drain_and_disconnect_server(
        pipe: &OwnedHandle,
        io_event: &OwnedHandle,
        stop_event: &OwnedHandle,
        deadline: Instant,
    ) {
        let mut sink = [0u8; 64];
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match read_overlapped(
                pipe.raw(),
                &mut sink,
                io_event.raw(),
                Some(stop_event.raw()),
                remaining,
            ) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
        }
        disconnect_server(pipe);
    }

    fn overlapped_transferred(pipe: HANDLE, overlapped: &OVERLAPPED) -> io::Result<usize> {
        let mut transferred = 0u32;
        // SAFETY: overlapped I/O completed or returned synchronously.
        match unsafe { GetOverlappedResult(pipe, overlapped, &mut transferred, false) } {
            Ok(()) => Ok(transferred as usize),
            Err(error) => {
                let code = win32_code(&error);
                if code == Some(ERROR_BROKEN_PIPE.0) || code == Some(ERROR_NO_DATA.0) {
                    Ok(0)
                } else if code == Some(ERROR_MORE_DATA.0) {
                    Ok(transferred as usize)
                } else {
                    Err(io::Error::from(error))
                }
            }
        }
    }

    fn wait_overlapped(
        pipe: HANDLE,
        overlapped: &OVERLAPPED,
        io_event: HANDLE,
        stop_event: Option<HANDLE>,
        timeout: Duration,
    ) -> io::Result<usize> {
        let timeout_ms = timeout.as_millis().min(u32::MAX as u128 - 1) as u32;
        let wait = if let Some(stop) = stop_event {
            let handles = [io_event, stop];
            // SAFETY: both handles are valid.
            unsafe { WaitForMultipleObjects(&handles, false, timeout_ms) }
        } else {
            // SAFETY: `io_event` is valid.
            unsafe { WaitForSingleObject(io_event, timeout_ms) }
        };
        if wait == WAIT_OBJECT_0 {
            overlapped_transferred(pipe, overlapped)
        } else {
            // SAFETY: cancel pending I/O and wait for cancellation before `overlapped` is dropped.
            unsafe {
                let _ = CancelIoEx(pipe, Some(overlapped));
                let mut transferred = 0u32;
                let _ = GetOverlappedResult(pipe, overlapped, &mut transferred, true);
            }
            if wait == WAIT_TIMEOUT {
                Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "IPC request deadline exceeded",
                ))
            } else {
                Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "IPC server stopped",
                ))
            }
        }
    }

    pub fn read_overlapped(
        pipe: HANDLE,
        buf: &mut [u8],
        io_event: HANDLE,
        stop_event: Option<HANDLE>,
        timeout: Duration,
    ) -> io::Result<usize> {
        if timeout.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "IPC request deadline exceeded",
            ));
        }
        // SAFETY: resetting event before starting overlapped I/O.
        unsafe { ResetEvent(io_event) }.map_err(io::Error::from)?;
        let mut overlapped = OVERLAPPED {
            hEvent: io_event,
            ..Default::default()
        };
        // SAFETY: `buf` and `overlapped` stay valid until `ReadFile` completes or is cancelled.
        let result = unsafe { ReadFile(pipe, Some(buf), None, Some(&mut overlapped)) };
        match result {
            Ok(()) => overlapped_transferred(pipe, &overlapped),
            Err(error) => {
                let code = win32_code(&error);
                if code == Some(ERROR_IO_PENDING.0) {
                    wait_overlapped(pipe, &overlapped, io_event, stop_event, timeout)
                } else if code == Some(ERROR_BROKEN_PIPE.0) || code == Some(ERROR_NO_DATA.0) {
                    Ok(0)
                } else if code == Some(ERROR_MORE_DATA.0) {
                    overlapped_transferred(pipe, &overlapped)
                } else if code == Some(ERROR_OPERATION_ABORTED.0) {
                    Err(io::Error::new(
                        io::ErrorKind::ConnectionAborted,
                        "IPC server stopped",
                    ))
                } else {
                    Err(io::Error::from(error))
                }
            }
        }
    }

    pub fn write_all_overlapped(
        pipe: HANDLE,
        mut data: &[u8],
        io_event: HANDLE,
        stop_event: Option<HANDLE>,
        deadline: Instant,
    ) -> io::Result<()> {
        while !data.is_empty() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "IPC write deadline exceeded",
                ));
            }
            // SAFETY: resetting event before starting overlapped I/O.
            unsafe { ResetEvent(io_event) }.map_err(io::Error::from)?;
            let mut overlapped = OVERLAPPED {
                hEvent: io_event,
                ..Default::default()
            };
            // SAFETY: `data` and `overlapped` stay valid until `WriteFile` completes or is cancelled.
            let result = unsafe { WriteFile(pipe, Some(data), None, Some(&mut overlapped)) };
            let n = match result {
                Ok(()) => overlapped_transferred(pipe, &overlapped)?,
                Err(error) => {
                    let code = win32_code(&error);
                    if code == Some(ERROR_IO_PENDING.0) {
                        wait_overlapped(pipe, &overlapped, io_event, stop_event, remaining)?
                    } else {
                        return Err(io::Error::from(error));
                    }
                }
            };
            if n == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "IPC pipe closed during write",
                ));
            }
            data = &data[n..];
        }
        Ok(())
    }

    pub struct PipeRequestReader<'a> {
        pipe: &'a OwnedHandle,
        io_event: &'a OwnedHandle,
        stop_event: Option<&'a OwnedHandle>,
        deadline: Instant,
        stopped: &'a AtomicBool,
    }

    impl<'a> PipeRequestReader<'a> {
        pub fn new(
            pipe: &'a OwnedHandle,
            io_event: &'a OwnedHandle,
            stop_event: Option<&'a OwnedHandle>,
            deadline: Instant,
            stopped: &'a AtomicBool,
        ) -> Self {
            Self {
                pipe,
                io_event,
                stop_event,
                deadline,
                stopped,
            }
        }
    }

    impl Read for PipeRequestReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.stopped.load(Ordering::Acquire) {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "IPC server stopped",
                ));
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            read_overlapped(
                self.pipe.raw(),
                buf,
                self.io_event.raw(),
                self.stop_event.map(OwnedHandle::raw),
                remaining,
            )
        }
    }

    pub struct PipeClient {
        handle: OwnedHandle,
        io_event: OwnedHandle,
        timeout: Duration,
    }

    impl PipeClient {
        pub fn connect(path: &str, deadline: Instant) -> io::Result<Self> {
            let wide_path = to_wide(path);
            loop {
                // SAFETY: `wide_path` is a valid NUL-terminated UTF-16 pipe path.
                let handle = unsafe {
                    CreateFileW(
                        PCWSTR(wide_path.as_ptr()),
                        GENERIC_READ.0 | GENERIC_WRITE.0,
                        FILE_SHARE_NONE,
                        None,
                        OPEN_EXISTING,
                        FILE_FLAG_OVERLAPPED,
                        None,
                    )
                };
                match handle {
                    Ok(handle) => {
                        return Ok(Self {
                            handle: OwnedHandle(handle),
                            io_event: create_event(true)?,
                            timeout: super::CLIENT_TIMEOUT,
                        });
                    }
                    Err(error) => {
                        let code = win32_code(&error);
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            return Err(io::Error::from(error));
                        }
                        if code == Some(ERROR_PIPE_BUSY.0) {
                            let wait_ms = remaining.as_millis().clamp(1, 200) as u32;
                            // SAFETY: `wide_path` is valid.
                            let _ = unsafe { WaitNamedPipeW(PCWSTR(wide_path.as_ptr()), wait_ms) };
                        } else if code == Some(ERROR_FILE_NOT_FOUND.0) {
                            std::thread::sleep(Duration::from_millis(20).min(remaining));
                        } else {
                            return Err(io::Error::from(error));
                        }
                    }
                }
            }
        }

        pub fn set_timeout(&mut self, timeout: Duration) {
            self.timeout = timeout;
        }
    }

    impl Read for PipeClient {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            read_overlapped(
                self.handle.raw(),
                buf,
                self.io_event.raw(),
                None,
                self.timeout,
            )
        }
    }

    impl Write for PipeClient {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            write_all_overlapped(
                self.handle.raw(),
                buf,
                self.io_event.raw(),
                None,
                Instant::now() + self.timeout,
            )?;
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}

/// Hold this lock for the lifetime of the settings process, independently of IPC.
#[cfg(unix)]
pub fn lock_settings(
    paths: &tecloid_core::storage::StoragePaths,
) -> std::io::Result<std::fs::File> {
    let dir = paths.settings_dir();
    std::fs::create_dir_all(&dir)?;
    lock_file(
        &dir.join("settings.lock"),
        "tecloid is already using this settings directory on another IPC endpoint",
    )
}

#[cfg(unix)]
fn lock_file(path: &std::path::Path, busy: &str) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).truncate(false).read(true).write(true);
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    let lock = options.open(path)?;
    lock.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => {
            std::io::Error::new(std::io::ErrorKind::AddrInUse, busy)
        }
        std::fs::TryLockError::Error(error) => error,
    })?;
    Ok(lock)
}

pub struct Server {
    #[cfg(unix)]
    listener: UnixListener,
    #[cfg(unix)]
    path: PathBuf,
    /// Held through socket cleanup; the lock file must never be unlinked.
    #[cfg(unix)]
    _lock: std::fs::File,
    #[cfg(windows)]
    pipe: Mutex<Option<win_pipe::OwnedHandle>>,
    #[cfg(windows)]
    stop_event: Arc<win_pipe::OwnedHandle>,
    stopped: Arc<AtomicBool>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Server {
    #[cfg(unix)]
    pub fn bind() -> std::io::Result<Self> {
        Self::bind_path(own_socket()?)
    }

    #[cfg(unix)]
    fn bind_path(path: PathBuf) -> std::io::Result<Self> {
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock = lock_file(
            std::path::Path::new(&lock_path),
            "tecloid is already running",
        )?;
        use std::os::unix::fs::FileTypeExt;
        match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_socket() => match UnixStream::connect(&path) {
                Ok(_) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::AddrInUse,
                        "tecloid is already running",
                    ));
                }
                Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
                    std::fs::remove_file(&path)?;
                }
                Err(error) => return Err(error),
            },
            Ok(_) => {
                return Err(std::io::Error::other(format!(
                    "IPC path {} is occupied by a non-socket file",
                    path.display()
                )));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        // The directory is private, so the socket is reachable only by us.
        let listener = UnixListener::bind(&path)?;
        Ok(Self {
            listener,
            path,
            _lock: lock,
            stopped: Arc::new(AtomicBool::new(false)),
            thread: Mutex::new(None),
        })
    }

    #[cfg(windows)]
    pub fn bind() -> std::io::Result<Self> {
        Self::bind_pipe(&win_pipe::own_pipe()?)
    }

    #[cfg(windows)]
    fn bind_pipe(path: &str) -> std::io::Result<Self> {
        let pipe = win_pipe::create_server_pipe(path)?;
        let stop_event = Arc::new(win_pipe::create_stop_event()?);
        Ok(Self {
            pipe: Mutex::new(Some(pipe)),
            stop_event,
            stopped: Arc::new(AtomicBool::new(false)),
            thread: Mutex::new(None),
        })
    }

    /// Serve requests on a background thread, handing commands to `dispatch`.
    #[cfg(unix)]
    pub fn start(&self, endpoint: Endpoint, dispatch: Dispatch) -> std::io::Result<()> {
        let listener = self.listener.try_clone()?;
        listener.set_nonblocking(true)?;
        let stopped = self.stopped.clone();
        let thread = std::thread::spawn(move || {
            while !stopped.load(Ordering::Acquire) {
                let mut stream = match listener.accept() {
                    Ok((stream, _)) => stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(ACCEPT_POLL);
                        continue;
                    }
                    Err(error) => {
                        log::warn!("IPC accept: {error}");
                        break;
                    }
                };
                let timeout = Some(REQUEST_TIMEOUT);
                if let Err(error) = stream
                    .set_nonblocking(false)
                    .and_then(|()| stream.set_read_timeout(timeout))
                    .and_then(|()| stream.set_write_timeout(timeout))
                {
                    log::warn!("IPC timeout: {error}");
                    continue;
                }
                let reader = RequestReader {
                    stream: &stream,
                    deadline: Instant::now() + REQUEST_TIMEOUT,
                    stopped: &stopped,
                };
                let reply = reply(receive(reader, &dispatch, endpoint));
                if stopped.load(Ordering::Acquire) {
                    break;
                }
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        *self
            .thread
            .lock()
            .map_err(|_| std::io::Error::other("IPC thread lock poisoned"))? = Some(thread);
        Ok(())
    }

    /// Serve requests on a background thread, handing commands to `dispatch`.
    #[cfg(windows)]
    pub fn start(&self, endpoint: Endpoint, dispatch: Dispatch) -> std::io::Result<()> {
        let pipe = self
            .pipe
            .lock()
            .map_err(|_| std::io::Error::other("IPC pipe lock poisoned"))?
            .take()
            .ok_or_else(|| std::io::Error::other("IPC server already started"))?;
        let io_event = win_pipe::create_io_event()?;
        let stopped = self.stopped.clone();
        let stop_event = self.stop_event.clone();
        let thread = std::thread::spawn(move || {
            while !stopped.load(Ordering::Acquire) {
                match win_pipe::connect_server(&pipe, &io_event, &stop_event) {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) if win_pipe::is_client_disconnect(&error) => {
                        win_pipe::disconnect_server(&pipe);
                        continue;
                    }
                    Err(error) => {
                        log::warn!("IPC accept: {error}");
                        break;
                    }
                }
                let deadline = Instant::now() + REQUEST_TIMEOUT;
                let reader = win_pipe::PipeRequestReader::new(
                    &pipe,
                    &io_event,
                    Some(&stop_event),
                    deadline,
                    &stopped,
                );
                let reply = reply(receive(reader, &dispatch, endpoint));
                if stopped.load(Ordering::Acquire) {
                    win_pipe::disconnect_server(&pipe);
                    break;
                }
                let wrote = win_pipe::write_all_overlapped(
                    pipe.raw(),
                    reply.as_bytes(),
                    io_event.raw(),
                    Some(stop_event.raw()),
                    deadline,
                );
                if wrote.is_ok() {
                    win_pipe::drain_and_disconnect_server(&pipe, &io_event, &stop_event, deadline);
                } else {
                    win_pipe::disconnect_server(&pipe);
                }
            }
        });
        *self
            .thread
            .lock()
            .map_err(|_| std::io::Error::other("IPC thread lock poisoned"))? = Some(thread);
        Ok(())
    }
}

impl Server {
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        #[cfg(windows)]
        win_pipe::signal_event(&self.stop_event);
        if let Ok(mut thread) = self.thread.lock()
            && let Some(thread) = thread.take()
            && thread.join().is_err()
        {
            log::error!("IPC server thread panicked");
        }
    }
}

#[cfg(unix)]
impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(windows)]
impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

fn reply(result: Result<(), Box<dyn std::error::Error>>) -> String {
    match result {
        Ok(()) => "queued\n".into(),
        Err(error) => format!("error: {error}\n"),
    }
}

fn receive(
    stream: impl Read,
    dispatch: &Dispatch,
    endpoint: Endpoint,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut line = String::new();
    BufReader::new(stream.take(MAX_REQUEST_BYTES)).read_line(&mut line)?;
    let received = Instant::now();
    let request: Request = serde_json::from_str(&line)?;
    let command = Command::parse(&request.command)?;
    endpoint.validate(&command)?;
    dispatch(
        command,
        Source::from_wire(request.source.as_deref()),
        forwarded_start(request.trigger_ns, received),
        request.token,
    )?;
    Ok(())
}

pub fn show_existing_settings() -> Result<(), Box<dyn std::error::Error>> {
    let command = Command::Show(crate::command::Window::Settings);
    #[cfg(unix)]
    return unix_client(&command, Some(Instant::now() + STARTUP_TIMEOUT));
    #[cfg(windows)]
    {
        let start = Instant::now();
        let deadline = start + STARTUP_TIMEOUT;
        let path = win_pipe::own_pipe()?;
        let mut stream = win_pipe::PipeClient::connect(&path, deadline)?;
        let timeout = deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(1));
        stream.set_timeout(timeout);
        exchange(stream, &command, Source::Ipc, start, None)
    }
}

#[cfg(unix)]
fn unix_client(
    command: &Command,
    deadline: Option<Instant>,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let path = own_socket()?;
    let stream = connect_when_ready(deadline, || UnixStream::connect(&path))?;
    let token = std::env::var("XDG_ACTIVATION_TOKEN").ok();
    let timeout = deadline.map_or(CLIENT_TIMEOUT, |deadline| {
        deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(1))
    });
    stream.set_timeout(timeout)?;
    exchange(stream, command, Source::Ipc, start, token)
}

#[cfg(unix)]
fn connect_when_ready<T>(
    deadline: Option<Instant>,
    mut connect: impl FnMut() -> std::io::Result<T>,
) -> std::io::Result<T> {
    loop {
        match connect() {
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                ) && deadline.is_some_and(|deadline| Instant::now() < deadline) =>
            {
                std::thread::sleep(ACCEPT_POLL);
            }
            result => return result,
        }
    }
}

/// Send to the socket named `name` in [`socket_dir`].
#[cfg(target_os = "linux")]
pub fn send(
    name: &str,
    command: &Command,
    source: Source,
    start: Instant,
    token: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let stream = UnixStream::connect(socket_path(name)?)?;
    stream.set_timeout(CLIENT_TIMEOUT)?;
    exchange(stream, command, source, start, token)
}

trait Stream: Read + Write {
    #[cfg(unix)]
    fn set_timeout(&self, timeout: Duration) -> std::io::Result<()>;
}

#[cfg(unix)]
impl Stream for UnixStream {
    fn set_timeout(&self, timeout: Duration) -> std::io::Result<()> {
        self.set_read_timeout(Some(timeout))?;
        self.set_write_timeout(Some(timeout))
    }
}

#[cfg(windows)]
impl Stream for win_pipe::PipeClient {}

fn exchange(
    mut stream: impl Stream,
    command: &Command,
    source: Source,
    start: Instant,
    token: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let request = Request {
        command: command.to_string(),
        token,
        source: Some(source.as_str().into()),
        trigger_ns: SystemTime::now()
            .checked_sub(start.elapsed())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos()),
    };
    writeln!(stream, "{}", serde_json::to_string(&request)?)?;
    let mut reply = String::new();
    BufReader::new(stream.take(MAX_REPLY_BYTES)).read_line(&mut reply)?;
    if reply != "queued\n" {
        return Err(reply.trim_end().to_owned().into());
    }
    Ok(())
}

/// Map a forwarded wall-clock trigger onto this process's monotonic clock.
/// Sensitive to clock changes during a measurement series.
fn forwarded_start(trigger_ns: Option<u128>, fallback: Instant) -> Instant {
    trigger_ns
        .and_then(|ns| {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()?
                .as_nanos();
            let age = u64::try_from(now.checked_sub(ns)?).ok()?;
            Instant::now().checked_sub(Duration::from_nanos(age))
        })
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex, mpsc};

    struct ObservedReader<R> {
        inner: R,
        first_read: Option<mpsc::Sender<()>>,
    }

    impl<R: Read> Read for ObservedReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let read = self.inner.read(buf)?;
            if read > 0
                && let Some(ready) = self.first_read.take()
            {
                ready.send(()).unwrap();
            }
            Ok(read)
        }
    }

    #[cfg(unix)]
    fn connection_pair() -> (Connection, Connection) {
        UnixStream::pair().unwrap()
    }

    #[cfg(windows)]
    fn test_pipe_path(label: &str) -> String {
        use std::sync::atomic::AtomicUsize;
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        win_pipe::pipe_path(&format!(
            "tecloid-ipc-test-{}-{label}-{id}",
            std::process::id()
        ))
        .unwrap()
    }

    #[cfg(windows)]
    fn connection_pair() -> (win_pipe::OwnedHandle, win_pipe::PipeClient) {
        let path = test_pipe_path("pair");
        let server = win_pipe::create_server_pipe(&path).unwrap();
        let io_event = win_pipe::create_io_event().unwrap();
        let stop = win_pipe::create_stop_event().unwrap();
        let client_path = path.clone();
        let connector = std::thread::spawn(move || {
            win_pipe::PipeClient::connect(&client_path, Instant::now() + CLIENT_TIMEOUT).unwrap()
        });
        assert!(win_pipe::connect_server(&server, &io_event, &stop).unwrap());
        let client = connector.join().unwrap();
        (server, client)
    }

    fn dispatch() -> (Dispatch, Arc<Mutex<Vec<Command>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let dispatch: Dispatch = Arc::new(move |command, _, _, _| {
            sink.lock().unwrap().push(command);
            Ok(())
        });
        (dispatch, seen)
    }

    fn line(command: &str) -> Vec<u8> {
        let request = Request {
            source: None,
            trigger_ns: None,
            command: command.into(),
            token: None,
        };
        format!("{}\n", serde_json::to_string(&request).unwrap()).into_bytes()
    }

    #[test]
    fn valid_and_invalid_requests_are_handled() {
        let (dispatch, seen) = dispatch();
        receive(&line("ping")[..], &dispatch, Endpoint::Settings).unwrap();
        receive(&line("hide")[..], &dispatch, Endpoint::Settings).unwrap();
        assert_eq!(*seen.lock().unwrap(), [Command::Ping, Command::Hide]);
        assert!(receive(&b"not json\n"[..], &dispatch, Endpoint::Settings).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn settings_lock_excludes_another_endpoint_for_the_same_directory() {
        let dir = tempfile::tempdir().unwrap();
        let paths = tecloid_core::storage::StoragePaths::new(
            dir.path().join("settings"),
            dir.path().join("data"),
        );
        let first = Server::bind_path(dir.path().join("first.sock")).unwrap();
        let lock = lock_settings(&paths).unwrap();
        let second = Server::bind_path(dir.path().join("second.sock")).unwrap();
        assert_eq!(
            lock_settings(&paths).unwrap_err().kind(),
            std::io::ErrorKind::AddrInUse,
        );
        drop((first, lock));
        assert!(lock_settings(&paths).is_ok());
        drop(second);
    }

    #[cfg(unix)]
    #[test]
    fn duplicate_launch_retries_until_the_socket_exists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.sock");
        let mut server = None;
        let mut attempts = 0;
        let deadline = Instant::now() + Duration::from_secs(1);
        connect_when_ready(Some(deadline), || {
            attempts += 1;
            if attempts == 2 {
                server = Some(Server::bind_path(path.clone())?);
            }
            UnixStream::connect(&path)
        })
        .unwrap();
        assert_eq!(attempts, 2);
    }

    #[cfg(unix)]
    #[test]
    fn socket_cleanup_preserves_another_endpoints_lock_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("first.sock");
        let server = Server::bind_path(path.clone()).unwrap();
        let lock_path = dir.path().join("first.sock.lock");
        assert!(Server::bind_path(lock_path.clone()).is_err());
        assert!(lock_path.is_file());
        assert_eq!(
            Server::bind_path(path).err().unwrap().kind(),
            std::io::ErrorKind::AddrInUse,
        );
        drop(server);
    }

    #[cfg(unix)]
    #[test]
    fn concurrent_binds_preserve_the_winning_socket() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        // Leave a stale socket, as after an unclean process exit.
        drop(UnixListener::bind(&path).unwrap());
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let threads: Vec<_> = (0..2)
            .map(|_| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let result = Server::bind_path(path.clone());
                    // Keep the winner alive until both bind attempts have finished.
                    barrier.wait();
                    match result {
                        Ok(server) => {
                            assert!(UnixStream::connect(&path).is_ok());
                            drop(server);
                            true
                        }
                        Err(error) => {
                            assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
                            false
                        }
                    }
                })
            })
            .collect();
        let won = threads
            .into_iter()
            .map(|thread| usize::from(thread.join().unwrap()))
            .sum::<usize>();
        assert_eq!(won, 1);
        assert!(!path.exists());
        // Cleanup releases the lock, allowing a subsequent instance to start.
        let server = Server::bind_path(path.clone()).unwrap();
        assert!(UnixStream::connect(&path).is_ok());
        drop(server);
    }

    #[cfg(windows)]
    #[test]
    fn pipe_names_reject_separators_and_empty() {
        assert!(win_pipe::pipe_path("").is_err());
        assert!(win_pipe::pipe_path(r"a\b").is_err());
        assert!(win_pipe::pipe_path("a/b").is_err());
        assert_eq!(win_pipe::pipe_path("valid").unwrap(), r"\\.\pipe\valid");
    }

    #[cfg(windows)]
    #[test]
    fn concurrent_binds_allow_only_one_pipe_instance() {
        let path = test_pipe_path("concurrent");
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let threads: Vec<_> = (0..2)
            .map(|_| {
                let path = path.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let result = Server::bind_pipe(&path);
                    barrier.wait();
                    match result {
                        Ok(server) => {
                            drop(server);
                            true
                        }
                        Err(error) => {
                            assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
                            false
                        }
                    }
                })
            })
            .collect();
        let won = threads
            .into_iter()
            .map(|thread| usize::from(thread.join().unwrap()))
            .sum::<usize>();
        assert_eq!(won, 1);
        drop(Server::bind_pipe(&path).unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn duplicate_launch_retries_until_the_pipe_exists() {
        let path = test_pipe_path("retry");
        let server_path = path.clone();
        let server_thread = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            let server = win_pipe::create_server_pipe(&server_path).unwrap();
            let io_event = win_pipe::create_io_event().unwrap();
            let stop = win_pipe::create_stop_event().unwrap();
            assert!(win_pipe::connect_server(&server, &io_event, &stop).unwrap());
            win_pipe::disconnect_server(&server);
        });
        let client = win_pipe::PipeClient::connect(&path, Instant::now() + CLIENT_TIMEOUT).unwrap();
        drop(client);
        server_thread.join().unwrap();
    }

    #[test]
    fn trickling_requests_cannot_extend_the_deadline() {
        let (reader, mut writer) = connection_pair();
        let finished = Arc::new(AtomicBool::new(false));
        let done = finished.clone();
        let writing = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(2);
            while !done.load(Ordering::Acquire) && Instant::now() < deadline {
                if writer.write_all(b" ").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let (dispatch, seen) = dispatch();
        let stopped = AtomicBool::new(false);
        let start = Instant::now();
        #[cfg(unix)]
        let inner = RequestReader {
            stream: &reader,
            deadline: start + Duration::from_millis(100),
            stopped: &stopped,
        };
        #[cfg(windows)]
        let io_event = win_pipe::create_io_event().unwrap();
        #[cfg(windows)]
        let inner = win_pipe::PipeRequestReader::new(
            &reader,
            &io_event,
            None,
            start + Duration::from_millis(100),
            &stopped,
        );
        let result = receive(inner, &dispatch, Endpoint::Settings);
        let elapsed = start.elapsed();
        finished.store(true, Ordering::Release);
        writing.join().unwrap();
        assert_eq!(
            result
                .unwrap_err()
                .downcast::<std::io::Error>()
                .unwrap()
                .kind(),
            std::io::ErrorKind::TimedOut
        );
        assert!(elapsed < Duration::from_millis(700), "{elapsed:?}");
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn stopping_interrupts_an_incomplete_request() {
        let (reader, mut writer) = connection_pair();
        let (dispatch, seen) = dispatch();
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        #[cfg(windows)]
        let stop_event = Arc::new(win_pipe::create_stop_event().unwrap());
        #[cfg(windows)]
        let stop_event_reader = stop_event.clone();
        let (ready, reading) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let receiving = std::thread::spawn(move || {
            #[cfg(unix)]
            let inner = RequestReader {
                stream: &reader,
                deadline: Instant::now() + Duration::from_secs(5),
                stopped: &stop,
            };
            #[cfg(windows)]
            let io_event = win_pipe::create_io_event().unwrap();
            #[cfg(windows)]
            let inner = win_pipe::PipeRequestReader::new(
                &reader,
                &io_event,
                Some(&stop_event_reader),
                Instant::now() + Duration::from_secs(5),
                &stop,
            );
            let result = receive(
                ObservedReader {
                    inner,
                    first_read: Some(ready),
                },
                &dispatch,
                Endpoint::Settings,
            );
            let kind = result
                .unwrap_err()
                .downcast::<std::io::Error>()
                .unwrap()
                .kind();
            done.send(kind).unwrap();
        });
        writer.write_all(b"{").unwrap();
        // Stop only once the reader has consumed the incomplete request.
        reading.recv_timeout(CLIENT_TIMEOUT).unwrap();
        stopped.store(true, Ordering::Release);
        #[cfg(windows)]
        win_pipe::signal_event(&stop_event);
        assert_eq!(
            finished.recv_timeout(Duration::from_millis(700)).unwrap(),
            std::io::ErrorKind::ConnectionAborted
        );
        receiving.join().unwrap();
        assert!(seen.lock().unwrap().is_empty());
    }

    #[test]
    fn stopping_the_server_joins_its_thread_and_is_repeatable() {
        #[cfg(unix)]
        let dir = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let server = Server::bind_path(dir.path().join("ipc.sock")).unwrap();
        #[cfg(windows)]
        let server = Server::bind_pipe(&test_pipe_path("stop")).unwrap();
        server.start(Endpoint::Settings, dispatch().0).unwrap();
        assert!(server.thread.lock().unwrap().is_some());
        server.stop();
        assert!(server.stopped.load(Ordering::Acquire));
        assert!(server.thread.lock().unwrap().is_none());
        server.stop();
    }

    #[test]
    fn fragmented_requests_are_not_dispatched_before_the_line_is_complete() {
        let (reader, mut writer) = connection_pair();
        let (dispatch, seen) = dispatch();
        let (ready, reading) = mpsc::channel();
        let receiving = std::thread::spawn(move || {
            let stopped = AtomicBool::new(false);
            #[cfg(unix)]
            let inner = RequestReader {
                stream: &reader,
                deadline: Instant::now() + CLIENT_TIMEOUT,
                stopped: &stopped,
            };
            #[cfg(windows)]
            let io_event = win_pipe::create_io_event().unwrap();
            #[cfg(windows)]
            let inner = win_pipe::PipeRequestReader::new(
                &reader,
                &io_event,
                None,
                Instant::now() + CLIENT_TIMEOUT,
                &stopped,
            );
            receive(
                ObservedReader {
                    inner,
                    first_read: Some(ready),
                },
                &dispatch,
                Endpoint::Settings,
            )
            .map_err(|error| error.to_string())
        });
        let payload = line("hide");
        let middle = payload.len() / 2;
        writer.write_all(&payload[..middle]).unwrap();
        reading.recv_timeout(CLIENT_TIMEOUT).unwrap();
        assert!(seen.lock().unwrap().is_empty());
        writer.write_all(&payload[middle..]).unwrap();
        receiving.join().unwrap().unwrap();
        assert_eq!(*seen.lock().unwrap(), [Command::Hide]);
    }

    #[test]
    fn accepted_connections_wait_for_fragmented_requests() {
        #[cfg(unix)]
        let dir = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        let path = dir.path().join("ipc.sock");
        #[cfg(unix)]
        let server = Server::bind_path(path.clone()).unwrap();
        #[cfg(windows)]
        let path = test_pipe_path("fragmented");
        #[cfg(windows)]
        let server = Server::bind_pipe(&path).unwrap();
        let (dispatch, seen) = dispatch();
        server.start(Endpoint::Settings, dispatch).unwrap();
        #[cfg(unix)]
        let mut stream = UnixStream::connect(path).unwrap();
        #[cfg(unix)]
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        #[cfg(windows)]
        let mut stream =
            win_pipe::PipeClient::connect(&path, Instant::now() + CLIENT_TIMEOUT).unwrap();
        #[cfg(windows)]
        stream.set_timeout(Duration::from_secs(2));
        // Exercise the full server path; the reader test above synchronizes
        // on the first fragment to check that partial lines are not dispatched.
        let payload = line("hide");
        let middle = payload.len() / 2;
        stream.write_all(&payload[..middle]).unwrap();
        stream.write_all(&payload[middle..]).unwrap();
        let mut response = String::new();
        BufReader::new(stream).read_line(&mut response).unwrap();
        assert_eq!(response, "queued\n");
        assert_eq!(*seen.lock().unwrap(), [Command::Hide]);
    }

    #[cfg(unix)]
    #[test]
    fn socket_names_stay_inside_the_private_dir() {
        assert!(socket_path("../escape.sock").is_err());
        assert!(socket_path("").is_err());
    }
    #[test]
    fn failed_dispatch_and_wrong_endpoint_are_not_acknowledged() {
        let dispatch: Dispatch = Arc::new(|_, _, _, _| Err("UI queue closed".into()));
        assert_eq!(
            reply(receive(&line("ping")[..], &dispatch, Endpoint::Settings)),
            "error: UI queue closed\n"
        );
        let (dispatch, seen) = self::dispatch();
        for (command, endpoint) in [
            ("popup-keymap null", Endpoint::Settings),
            ("execute KeyA", Endpoint::PopupWorker),
            ("show settings", Endpoint::PopupWorker),
        ] {
            assert!(receive(&line(command)[..], &dispatch, endpoint).is_err());
        }
        assert!(seen.lock().unwrap().is_empty());
    }
}

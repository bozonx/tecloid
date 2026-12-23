//! Black-box CLI ↔ IPC integration tests using the real `tecloid` binary
//! against an isolated IPC listener on a temporary runtime directory.

use std::process::Command as ProcessCommand;

const BIN: &str = env!("CARGO_BIN_EXE_tecloid");

#[test]
fn cli_help_and_version_exit_cleanly() {
    let help = ProcessCommand::new(BIN).arg("--help").output().unwrap();
    assert!(help.status.success(), "{help:?}");
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(
        stdout.contains("usage: tecloid"),
        "unexpected help: {stdout}"
    );

    let version = ProcessCommand::new(BIN).arg("--version").output().unwrap();
    assert!(version.status.success(), "{version:?}");
    let stdout = String::from_utf8_lossy(&version.stdout);
    assert!(
        stdout.starts_with("tecloid "),
        "unexpected version: {stdout}"
    );
}

#[test]
fn cli_unknown_command_fails_with_usage() {
    let output = ProcessCommand::new(BIN)
        .arg("not-a-valid-command")
        .output()
        .unwrap();
    assert!(!output.status.success(), "expected failure: {output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("usage: tecloid"),
        "unexpected stderr: {stderr}"
    );
}

#[cfg(unix)]
#[test]
fn second_instance_activates_running_settings_over_ipc() {
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::{fs::PermissionsExt, net::UnixListener},
        sync::mpsc,
        time::Duration,
    };

    let runtime_dir = tempfile::tempdir().unwrap();
    let dev_dir = tempfile::tempdir().unwrap();
    let socket_dir = runtime_dir.path().join("tecloid-slint-shell");
    std::fs::create_dir_all(&socket_dir).unwrap();
    std::fs::set_permissions(&socket_dir, std::fs::Permissions::from_mode(0o700)).unwrap();

    let socket_name = format!("cli-ipc-{}.sock", std::process::id());
    let socket_path = socket_dir.join(&socket_name);
    let listener = UnixListener::bind(&socket_path).unwrap();

    let (tx, rx) = mpsc::channel();
    let server_thread = std::thread::spawn(move || {
        // The first connection is the single-instance liveness probe (closes without sending);
        // the second connection sends the activation request.
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line).unwrap();
            if read == 0 {
                continue;
            }
            stream.write_all(b"queued\n").unwrap();
            stream.flush().unwrap();
            tx.send(line).unwrap();
            break;
        }
    });

    let output = ProcessCommand::new(BIN)
        .env("XDG_RUNTIME_DIR", runtime_dir.path())
        .env("TECLOID_SOCKET", &socket_name)
        .env("TECLOID_DEV_DIR", dev_dir.path())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "second instance failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    let request_line = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    server_thread.join().unwrap();

    let request: serde_json::Value = serde_json::from_str(&request_line).unwrap();
    assert_eq!(request["command"], "show settings");
}

#[cfg(unix)]
#[test]
fn second_instance_with_minimized_leaves_running_instance_alone() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::{fs::PermissionsExt, net::UnixListener},
        sync::mpsc,
        time::Duration,
    };

    let runtime_dir = tempfile::tempdir().unwrap();
    let dev_dir = tempfile::tempdir().unwrap();
    let socket_dir = runtime_dir.path().join("tecloid-slint-shell");
    std::fs::create_dir_all(&socket_dir).unwrap();
    std::fs::set_permissions(&socket_dir, std::fs::Permissions::from_mode(0o700)).unwrap();

    let socket_name = format!("cli-ipc-min-{}.sock", std::process::id());
    let socket_path = socket_dir.join(&socket_name);
    let listener = UnixListener::bind(&socket_path).unwrap();

    let (tx, rx) = mpsc::channel();
    let server_thread = std::thread::spawn(move || {
        // Expect only the single-instance liveness probe (EOF without a command).
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut line = String::new();
        let read = BufReader::new(&stream).read_line(&mut line).unwrap();
        tx.send((read, line)).unwrap();
    });

    let output = ProcessCommand::new(BIN)
        .arg("--minimized")
        .env("XDG_RUNTIME_DIR", runtime_dir.path())
        .env("TECLOID_SOCKET", &socket_name)
        .env("TECLOID_DEV_DIR", dev_dir.path())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "second --minimized instance failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    let (bytes, line) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    server_thread.join().unwrap();
    assert_eq!(bytes, 0, "expected liveness probe only, got: {line:?}");
}

#[cfg(unix)]
#[test]
fn second_instance_surfaces_server_error_reply() {
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::{fs::PermissionsExt, net::UnixListener},
        time::Duration,
    };

    let runtime_dir = tempfile::tempdir().unwrap();
    let dev_dir = tempfile::tempdir().unwrap();
    let socket_dir = runtime_dir.path().join("tecloid-slint-shell");
    std::fs::create_dir_all(&socket_dir).unwrap();
    std::fs::set_permissions(&socket_dir, std::fs::Permissions::from_mode(0o700)).unwrap();

    let socket_name = format!("cli-ipc-err-{}.sock", std::process::id());
    let socket_path = socket_dir.join(&socket_name);
    let listener = UnixListener::bind(&socket_path).unwrap();

    let server_thread = std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line).unwrap();
            if read == 0 {
                continue;
            }
            stream.write_all(b"error: busy\n").unwrap();
            stream.flush().unwrap();
            break;
        }
    });

    let output = ProcessCommand::new(BIN)
        .env("XDG_RUNTIME_DIR", runtime_dir.path())
        .env("TECLOID_SOCKET", &socket_name)
        .env("TECLOID_DEV_DIR", dev_dir.path())
        .output()
        .unwrap();

    server_thread.join().unwrap();
    assert!(
        !output.status.success(),
        "expected failure on server error reply: {output:?}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("busy"),
        "expected server error in stderr, got: {stderr}"
    );
}

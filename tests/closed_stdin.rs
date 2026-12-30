//! `kaps watch` without a config file must fail, not hang, once stdin is closed
//! (e.g. when started by launchd).

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::tempdir;

/// Generous, because the setup first lists devices via `system_profiler`.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Run `kaps watch` with an empty home directory, feed it `input`, close stdin,
/// and assert that it exits with an error without writing a config file.
fn assert_setup_fails(input: &str) {
    let home = tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_kaps"))
        .arg("watch")
        .env("HOME", home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The handle is dropped at the end of the statement, which closes stdin.
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > TIMEOUT {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("kaps watch did not exit after stdin was closed");
        }
        thread::sleep(Duration::from_millis(50));
    };

    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    assert!(!status.success());
    assert!(stderr.contains("stdin was closed"), "stderr: {stderr}");
    assert!(
        !home
            .path()
            .join(".config/ke_auto_profile_switcher/config.yml")
            .exists()
    );
}

#[test]
fn watch_fails_when_stdin_is_closed_from_the_start() {
    assert_setup_fails("");
}

#[test]
fn watch_fails_when_stdin_closes_at_the_product_id_prompt() {
    assert_setup_fails("Default\n1\n");
}

#[test]
fn watch_fails_when_stdin_closes_at_the_profile_prompt() {
    assert_setup_fails("Default\n2\nMagic Keyboard\nMy Keyboard\n");
}

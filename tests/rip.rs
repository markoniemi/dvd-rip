//! The rip phase's process layer, tested without a disc. A PowerShell stub
//! stands in for `makemkvcon64.exe` and replays a recording of real MakeMKV
//! output, so `run_logged` sees the same lines and exit code it would see from
//! the real tool. This does not test title parsing: that needs a disc, and the
//! rip command that parses titles is not written yet.

mod common;

use common::fixtures_dir as fixtures;
use dvdrip::proc::{run_logged, LogFile, Progress};
use std::ffi::OsString;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn replayed_makemkv_output_is_logged_line_for_line() {
    let dir = TempDir::new().unwrap();
    let log_path = dir.path().join("rip.log");
    let mut log = LogFile::create(&log_path).unwrap();

    let args: Vec<OsString> = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]
        .iter()
        .map(OsString::from)
        .chain([
            fixtures().join("makemkvcon-stub.ps1").into_os_string(),
            "-Replay".into(),
            fixtures().join("makemkv-no-drive.txt").into_os_string(),
        ])
        .collect();

    let code = run_logged(
        Path::new("powershell.exe"),
        &args,
        &mut log,
        "rip",
        Progress::Off,
    )
    .expect("the stub runs");
    assert_eq!(code, 0, "the recording's exit code");
    drop(log);

    let recorded = std::fs::read_to_string(fixtures().join("makemkv-no-drive.txt")).unwrap();
    let logged = std::fs::read_to_string(&log_path).unwrap();
    let logged_lines: Vec<&str> = logged.lines().map(str::trim_end).collect();
    let recorded_lines: Vec<&str> = recorded
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect();
    assert!(
        recorded_lines
            .iter()
            .all(|line| logged_lines.contains(line)),
        "every recorded line should appear in the log"
    );
    assert!(logged.contains("Failed to open disc"));
}

#[test]
fn a_missing_stub_is_an_error_not_a_silent_success() {
    let dir = TempDir::new().unwrap();
    let mut log = LogFile::create(&dir.path().join("rip.log")).unwrap();
    let result = run_logged(
        Path::new("this-tool-does-not-exist.exe"),
        &[],
        &mut log,
        "rip",
        Progress::Off,
    );
    assert!(result.is_err(), "starting a missing tool must fail");
}

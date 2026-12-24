use dvdrip::proc::{run_logged, LogFile, Progress};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn cmd() -> PathBuf {
    PathBuf::from(r"C:\Windows\System32\cmd.exe")
}

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

fn log_in(dir: &Path) -> (PathBuf, LogFile) {
    let path = dir.join("run.log");
    let log = LogFile::create(&path).unwrap();
    (path, log)
}

#[test]
fn non_utf8_tool_output_is_logged_lossily_without_panic() {
    // Built from components so the separators are backslashes: cmd's `type`
    // rejects forward slashes.
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("cp1252-banner.bin");
    let dir = TempDir::new().unwrap();
    let (log_path, mut log) = log_in(dir.path());

    let code = run_logged(
        &cmd(),
        &args(&["/C", "type", fixture.to_str().unwrap()]),
        &mut log,
        "test",
        Progress::Off,
    )
    .unwrap();
    drop(log);

    assert_eq!(code, 0);
    let logged = std::fs::read_to_string(&log_path).unwrap();
    assert!(logged.contains("Found "), "plain text kept: {logged:?}");
    assert!(
        logged.contains('\u{FFFD}'),
        "bad bytes become U+FFFD: {logged:?}"
    );
}

#[test]
fn exit_code_is_returned() {
    let dir = TempDir::new().unwrap();
    let (_, mut log) = log_in(dir.path());
    let code = run_logged(
        &cmd(),
        &args(&["/C", "exit", "3"]),
        &mut log,
        "test",
        Progress::Off,
    )
    .unwrap();
    assert_eq!(code, 3);
}

#[test]
fn stderr_is_logged_too() {
    let dir = TempDir::new().unwrap();
    let (log_path, mut log) = log_in(dir.path());
    run_logged(
        &cmd(),
        &args(&["/C", "echo oops 1>&2"]),
        &mut log,
        "test",
        Progress::Off,
    )
    .unwrap();
    drop(log);
    assert!(std::fs::read_to_string(&log_path).unwrap().contains("oops"));
}

#[test]
fn argument_with_spaces_and_umlauts_reaches_the_tool_intact() {
    let dir = TempDir::new().unwrap();
    let odd = dir.path().join("Kikis Delivery Äö.txt");
    std::fs::write(&odd, "marker\r\n").unwrap();
    let (log_path, mut log) = log_in(dir.path());
    let code = run_logged(
        &cmd(),
        &args(&["/C", "type", odd.to_str().unwrap()]),
        &mut log,
        "test",
        Progress::Off,
    )
    .unwrap();
    drop(log);
    assert_eq!(code, 0);
    assert!(std::fs::read_to_string(&log_path)
        .unwrap()
        .contains("marker"));
}

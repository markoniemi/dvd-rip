use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

/// `dvdrip doctor` reads config.toml and names the tool it was told about,
/// with the path and the source. Whether any other tool is installed depends on
/// the machine, so this test checks only the tool it configures. The missing
/// case is covered deterministically by `doctor_report_names_a_missing_tool`.
#[test]
fn doctor_names_a_configured_tool_its_path_and_its_source() {
    let dir = TempDir::new().unwrap();
    let existing = dir.path().join("seconv.exe");
    std::fs::write(&existing, b"").unwrap();
    std::fs::write(
        dir.path().join("config.toml"),
        format!("Seconv_Exe = {:?}\n", existing.to_str().unwrap()),
    )
    .unwrap();

    Command::cargo_bin("dvdrip")
        .unwrap()
        .arg("--config-dir")
        .arg(dir.path())
        .arg("doctor")
        .assert()
        .stdout(predicate::str::contains("seconv"))
        .stdout(predicate::str::contains(existing.to_str().unwrap()))
        .stdout(predicate::str::contains("from config.toml (Seconv_Exe)"))
        .stdout(predicate::str::contains("MakeMKV"));
}

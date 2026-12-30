//! `dvdrip name-episodes` run for real on the generated season `tests/media/Test_Show_S01`
//! (two episodes, a Play All of both, and a copy of episode one). Each test copies the
//! season into a temporary folder and uses `tests/media/test-config.toml` as its
//! config, so the low thresholds in that file are what decide the result.
//! Regenerate the season with `tests/media/make-media.ps1`.

mod common;

use assert_cmd::Command;
use common::media_dir;
use predicates::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const SEASON: &str = "Test_Show_S01";

/// A temporary config folder (with the test config as `config.toml`) and a root
/// holding a fresh copy of the season.
struct Sandbox {
    _dir: TempDir,
    config: PathBuf,
    root: PathBuf,
}

impl Sandbox {
    fn new() -> Sandbox {
        let dir = TempDir::new().unwrap();
        let config = dir.path().join("cfg");
        let root = dir.path().join("root");
        fs::create_dir_all(&config).unwrap();
        fs::create_dir_all(&root).unwrap();
        fs::copy(
            media_dir().join("test-config.toml"),
            config.join("config.toml"),
        )
        .unwrap();
        copy_flat(&media_dir().join(SEASON), &root.join(SEASON));
        Sandbox {
            _dir: dir,
            config,
            root,
        }
    }

    fn season(&self) -> PathBuf {
        self.root.join(SEASON)
    }

    fn run(&self, extra: &[&str]) -> assert_cmd::assert::Assert {
        Command::cargo_bin("dvdrip")
            .unwrap()
            .arg("--config-dir")
            .arg(&self.config)
            .arg("name-episodes")
            .args(["--dir-name", SEASON])
            .arg("--root")
            .arg(&self.root)
            .args(extra)
            .assert()
    }
}

fn copy_flat(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
    }
}

#[test]
fn dry_run_prints_the_plan_and_moves_nothing() {
    let sandbox = Sandbox::new();

    sandbox
        .run(&[])
        .success()
        .stdout(predicate::str::contains("Test_Show_S01_t01.mkv -> E01.mkv"))
        .stdout(predicate::str::contains("Test_Show_S01_t02.mkv -> E02.mkv"))
        .stdout(predicate::str::contains(
            "Test_Show_S01_t03.mkv -> _extra\\PlayAll_E01-E02.mkv",
        ))
        .stdout(predicate::str::contains("Dry run."));

    assert!(sandbox.season().join("Test_Show_S01_t01.mkv").exists());
    assert!(!sandbox.season().join("E01.mkv").exists());
    assert!(!sandbox.season().join("rename-log.txt").exists());
}

#[test]
fn execute_moves_each_title_to_its_target_and_logs_every_move() {
    let sandbox = Sandbox::new();

    sandbox.run(&["--execute"]).success();

    let season = sandbox.season();
    assert!(season.join("E01.mkv").exists());
    assert!(season.join("E02.mkv").exists());
    assert!(season.join("_extra/PlayAll_E01-E02.mkv").exists());
    assert!(season
        .join("_extra/Test_Show_S01_t04_duplicate.mkv")
        .exists());
    assert!(!season.join("Test_Show_S01_t01.mkv").exists());

    let log = fs::read_to_string(season.join("rename-log.txt")).unwrap();
    assert!(log.starts_with("# NameEpisodes "), "log was: {log}");
    assert!(log.contains("Test_Show_S01_t01.mkv -> E01.mkv"));
    assert!(log.contains("Test_Show_S01_t04.mkv -> _extra\\Test_Show_S01_t04_duplicate.mkv"));
}

#[test]
fn a_second_run_after_execute_has_nothing_to_do() {
    let sandbox = Sandbox::new();
    sandbox.run(&["--execute"]).success();

    sandbox
        .run(&["--execute"])
        .success()
        .stdout(predicate::str::contains("Nothing to do."));
}

#[test]
fn execute_refuses_to_overwrite_an_existing_target() {
    // A file already at a target. It sits in _extra/, which the command does not read,
    // so the run gets as far as the overwrite check and stops there.
    let sandbox = Sandbox::new();
    let existing = sandbox
        .season()
        .join("_extra/Test_Show_S01_t04_duplicate.mkv");
    fs::create_dir_all(existing.parent().unwrap()).unwrap();
    fs::write(&existing, b"keep me").unwrap();

    sandbox
        .run(&["--execute"])
        .code(1)
        .stdout(predicate::str::contains("target already exists"))
        .stdout(predicate::str::contains("Nothing moved."));

    assert_eq!(fs::read(&existing).unwrap(), b"keep me");
    assert!(sandbox.season().join("Test_Show_S01_t01.mkv").exists());
    assert!(!sandbox.season().join("E01.mkv").exists());
    assert!(!sandbox.season().join("rename-log.txt").exists());
}

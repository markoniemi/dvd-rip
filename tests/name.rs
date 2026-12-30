//! The `name-episodes` command's file handling: which files it reads, in what order,
//! which it leaves alone while a rip may still be writing them, and when it refuses
//! to rename. The classification itself is in `tests/episodes.rs`.

use dvdrip::cmd_name::{blockers, season_files, split_settled, title_order, utc_stamp};
use dvdrip::episodes::plan::{Plan, Planned, Step};
use dvdrip::episodes::rules::Kind;
use std::fs::{self, File};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::TempDir;

fn touch(dir: &TempDir, name: &str) -> PathBuf {
    let path = dir.path().join(name);
    fs::write(&path, b"x").unwrap();
    path
}

#[test]
fn makemkv_title_index_gives_disc_order() {
    assert_eq!(title_order("Show_S01_t04"), 4);
    assert_eq!(title_order("Show_S01_t12"), 12);
    assert_eq!(
        title_order("E04"),
        10_000,
        "a hand-renamed file has no index"
    );
}

#[test]
fn season_files_are_mkv_only_and_in_disc_order() {
    let dir = TempDir::new().unwrap();
    touch(&dir, "Show_t02.mkv");
    touch(&dir, "Show_t01.mkv");
    touch(&dir, "extras.avi");
    touch(&dir, "E05.MKV");

    let names: Vec<String> = season_files(dir.path())
        .unwrap()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, vec!["Show_t01.mkv", "Show_t02.mkv", "E05.MKV"]);
}

#[test]
fn a_folder_without_mkv_yields_nothing_to_do() {
    // P4 in docs/UseCases.md: the command only ever looks at .mkv files.
    let dir = TempDir::new().unwrap();
    touch(&dir, "movie.avi");
    touch(&dir, "notes.txt");

    assert!(season_files(dir.path()).unwrap().is_empty());
}

#[test]
fn a_file_written_moments_ago_is_busy_and_an_old_one_is_settled() {
    let dir = TempDir::new().unwrap();
    let old = touch(&dir, "old_t01.mkv");
    let fresh = touch(&dir, "fresh_t02.mkv");
    let long_ago = SystemTime::now() - Duration::from_secs(600);
    File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(long_ago)
        .unwrap();

    let (settled, busy) = split_settled(
        vec![old.clone(), fresh.clone()],
        SystemTime::now(),
        Duration::from_secs(30),
    );

    assert_eq!(settled, vec![old]);
    assert_eq!(busy, vec![fresh]);
}

fn planned(name: &str, target: &str, step: Step) -> Planned {
    Planned {
        name: name.to_string(),
        kind: Kind::Episode,
        evidence: String::new(),
        episodes: vec![1],
        target: Some(target.to_string()),
        step,
    }
}

#[test]
fn a_rename_onto_an_existing_file_is_refused() {
    let dir = TempDir::new().unwrap();
    touch(&dir, "E01.mkv");
    touch(&dir, "raw_t01.mkv");
    let plan = Plan {
        items: vec![planned(
            "raw_t01.mkv",
            "E01.mkv",
            Step::Rename("E01.mkv".into()),
        )],
        warnings: vec![],
    };

    let blocked = blockers(dir.path(), &plan);

    assert_eq!(blocked.len(), 1, "blockers were: {blocked:?}");
    assert!(blocked[0].contains("E01.mkv"));
}

#[test]
fn a_title_already_at_its_target_is_not_a_blocker() {
    let dir = TempDir::new().unwrap();
    touch(&dir, "E01.mkv");
    let plan = Plan {
        items: vec![planned("E01.mkv", "E01.mkv", Step::AlreadyCorrect)],
        warnings: vec![],
    };

    assert!(blockers(dir.path(), &plan).is_empty());
}

#[test]
fn the_rename_log_stamp_is_utc_and_dated() {
    // 1_000_000_000 seconds after the epoch is 2001-09-09 01:46:40 UTC.
    let at = UNIX_EPOCH + Duration::from_secs(1_000_000_000);

    assert_eq!(utc_stamp(at), "2001-09-09 01:46:40 UTC");
}

#[test]
fn two_titles_renamed_to_one_name_are_refused_before_any_move() {
    // Neither target exists yet, so only the plan itself shows the clash.
    let dir = TempDir::new().unwrap();
    touch(&dir, "Show_t03.mkv");
    touch(&dir, "Show_t07.mkv");
    let plan = Plan {
        items: vec![
            planned(
                "Show_t03.mkv",
                "_extra\\PlayAll_E01-E02.mkv",
                Step::Rename("_extra\\PlayAll_E01-E02.mkv".into()),
            ),
            planned(
                "Show_t07.mkv",
                "_extra\\playall_e01-e02.MKV",
                Step::Rename("_extra\\playall_e01-e02.MKV".into()),
            ),
        ],
        warnings: vec![],
    };

    let blocked = blockers(dir.path(), &plan);

    assert_eq!(blocked.len(), 1, "blockers were: {blocked:?}");
    assert!(blocked[0].contains("both be renamed"));
}

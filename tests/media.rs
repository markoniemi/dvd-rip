//! Tests against the small generated media in `tests/media/`. Regenerate the
//! files with `tests/media/make-media.ps1`. The default tests need mkvmerge and
//! mkvextract; the HandBrakeCLI encode test is `#[ignore]`d and runs locally only.
//! They fail with the missing tool's name if one is absent.

mod common;

use common::{media_dir, tool_path, tools};
use dvdrip::config::Config;
use dvdrip::mkv;
use dvdrip::naming;
use std::path::PathBuf;
use std::process::Command;
use tempfile::TempDir;

const MAX_FILE_BYTES: u64 = 300_000;
const MAX_TOTAL_BYTES: u64 = 1_000_000;

fn episode() -> PathBuf {
    media_dir().join("test-show-s01e01.mkv")
}

fn media_files() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(media_dir())
        .expect("tests/media exists")
        .map(|entry| entry.expect("readable entry").path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("mkv" | "idx" | "sub")
            )
        })
        .collect();
    files.sort();
    files
}

#[test]
fn media_files_stay_within_size_limits() {
    let files = media_files();
    assert!(!files.is_empty(), "no generated media found");
    let mut total = 0;
    for path in &files {
        let len = std::fs::metadata(path).expect("file metadata").len();
        assert!(
            len <= MAX_FILE_BYTES,
            "{} is {len} bytes, over {MAX_FILE_BYTES}",
            path.display()
        );
        total += len;
    }
    assert!(
        total <= MAX_TOTAL_BYTES,
        "media totals {total} bytes, over {MAX_TOTAL_BYTES}"
    );
}

#[test]
fn test_config_lowers_the_minimums() {
    let text = std::fs::read_to_string(media_dir().join("test-config.toml")).unwrap();
    let cfg = Config::from_toml_str(&text).unwrap();
    assert_eq!(cfg.min_length_seconds, 5);
    assert_eq!(cfg.min_episode_seconds, 3);
    assert_eq!(cfg.max_episode_seconds, 120);
}

#[test]
fn classify_reads_duration_and_chapters_of_the_episode() {
    let facts = mkv::facts_for(&episode(), &tools()).expect("facts_for on the generated file");
    assert!(
        (facts.duration - 60.0).abs() < 1.0,
        "duration was {}",
        facts.duration
    );
    assert_eq!(facts.chapters, 4);
    assert_eq!(facts.chapter_start, vec![0.0, 15.0, 30.0, 45.0]);
}

#[test]
fn subtitle_tracks_are_listed_for_the_episode() {
    let tracks = mkv::subtitle_tracks(&episode(), &tools()).expect("subtitle_tracks");
    assert_eq!(tracks.len(), 2, "SRT and VobSub");
    assert!(tracks.iter().all(|t| t.language.as_deref() == Some("fin")));
}

#[test]
#[ignore = "HandBrake encode runs locally only; run with `cargo test --test media -- --ignored`"]
fn handbrake_encodes_the_episode() {
    let tools = tools();
    let handbrake = tool_path(&tools, "HandBrakeCLI");
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("encoded.mkv");
    let result = Command::new(handbrake)
        .arg("-i")
        .arg(episode())
        .arg("-o")
        .arg(&out)
        .args(["-e", "x264", "-q", "30", "--optimize"])
        .output()
        .expect("HandBrakeCLI starts");
    assert!(
        result.status.success(),
        "HandBrakeCLI failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let len = std::fs::metadata(&out).expect("encoded file written").len();
    assert!(len > 0, "encoded file is empty");
}

#[test]
fn name_gives_the_series_episode_name() {
    assert_eq!(
        naming::output_name("Test_Show_S01", "E01", false),
        "Test Show - S01E01.mkv"
    );
}

//! The OCR phase: seconv turns a VobSub pair in `tests/media/` into SRT text,
//! using Tesseract. seconv looks for Tesseract on PATH, so the test adds
//! Tesseract's folder to the child's PATH. Needs seconv and Tesseract installed.

mod common;

use common::{media_dir, tool_path, tools};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

/// Runs seconv on `idx` and returns the SRT it wrote, named `<idx stem>.srt`.
fn ocr_to_srt(idx: &str) -> String {
    let tools = tools();
    let seconv = tool_path(&tools, "seconv");
    let tesseract_dir = Path::new(&tool_path(&tools, "tesseract"))
        .parent()
        .expect("tesseract has a folder")
        .to_path_buf();

    // seconv finds Tesseract through PATH, so put its folder first.
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<PathBuf> = std::iter::once(tesseract_dir)
        .chain(std::env::split_paths(&path))
        .collect();

    let out = TempDir::new().unwrap();
    let result = Command::new(seconv)
        .arg(media_dir().join(idx))
        .arg("SubRip")
        .arg("--output-folder")
        .arg(out.path())
        .env("PATH", std::env::join_paths(dirs).unwrap())
        .output()
        .expect("seconv starts");
    assert!(
        result.status.success(),
        "seconv failed:\n{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let name = Path::new(idx).with_extension("srt");
    std::fs::read_to_string(out.path().join(name)).expect("seconv wrote the SRT")
}

/// Both recorded cues must come back as text.
fn assert_both_cues_recognised(srt: &str) {
    assert!(
        srt.contains("Hello from the test"),
        "first cue not recognised:\n{srt}"
    );
    assert!(
        srt.contains("Second line of subtitles"),
        "second cue not recognised:\n{srt}"
    );
}

#[test]
fn vobsub_pair_is_ocr_converted_to_the_recorded_text() {
    let srt = ocr_to_srt("test-subs.idx");
    assert_both_cues_recognised(&srt);
    assert!(srt.contains("00:00:02,000 --> "), "first cue start:\n{srt}");
}

/// UC-13: a forced-only track with two cues is a success, not an empty result.
#[test]
fn forced_only_track_with_two_cues_converts_as_a_success() {
    let idx = std::fs::read_to_string(media_dir().join("test-forced.idx")).unwrap();
    assert!(
        idx.contains("forced subs: ON"),
        "test-forced.idx is not a forced-only index"
    );
    assert_both_cues_recognised(&ocr_to_srt("test-forced.idx"));
}

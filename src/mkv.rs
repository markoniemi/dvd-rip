//! Facts read from a Matroska file: its duration, its chapter marks and its
//! subtitle tracks. The parsers are pure functions over the tools' output, so
//! they are tested against recorded fixtures. The `facts_for` and
//! `subtitle_tracks` wrappers run the tools.

use crate::tools::Tools;
use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq)]
pub struct TitleFacts {
    pub duration: f64,
    pub chapters: usize,
    /// Start of each chapter in seconds, ascending.
    pub chapter_start: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleTrack {
    pub id: u64,
    /// `None` when mkvmerge reports no language for the track. The `und`
    /// fallback belongs to the caller.
    pub language: Option<String>,
}

#[derive(Deserialize)]
struct MkvmergeJson {
    container: Container,
    #[serde(default)]
    tracks: Vec<Track>,
}

#[derive(Deserialize)]
struct Container {
    properties: ContainerProperties,
}

#[derive(Deserialize)]
struct ContainerProperties {
    /// Nanoseconds.
    duration: u64,
}

#[derive(Deserialize)]
struct Track {
    id: u64,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    properties: TrackProperties,
}

#[derive(Deserialize, Default)]
struct TrackProperties {
    language: Option<String>,
}

static CHAPTER_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^CHAPTER\d+=(\d+):(\d{1,2}):(\d{1,2}(?:\.\d+)?)$").unwrap());

/// Duration of the file in seconds, from `mkvmerge -J`.
pub fn parse_duration_seconds(json: &str) -> Result<f64> {
    let parsed: MkvmergeJson = serde_json::from_str(json).context("mkvmerge -J output")?;
    Ok(parsed.container.properties.duration as f64 / 1e9)
}

/// Subtitle tracks from `mkvmerge -J`. No subtitle track gives an empty list.
pub fn parse_subtitle_tracks(json: &str) -> Result<Vec<SubtitleTrack>> {
    let parsed: MkvmergeJson = serde_json::from_str(json).context("mkvmerge -J output")?;
    Ok(parsed
        .tracks
        .into_iter()
        .filter(|t| t.kind == "subtitles")
        .map(|t| SubtitleTrack {
            id: t.id,
            language: t.properties.language,
        })
        .collect())
}

/// Chapter starts from `mkvextract <file> chapters -s`. A line that does not
/// parse is skipped, not fatal.
pub fn parse_chapter_starts(dump: &str) -> Vec<f64> {
    dump.lines()
        .filter_map(|line| {
            let caps = CHAPTER_LINE.captures(line.trim())?;
            let hours: f64 = caps[1].parse().ok()?;
            let minutes: f64 = caps[2].parse().ok()?;
            let seconds: f64 = caps[3].parse().ok()?;
            Some(hours * 3600.0 + minutes * 60.0 + seconds)
        })
        .collect()
}

/// Run a tool and return its stdout, decoded lossily. Output is not
/// guaranteed UTF-8, so a bad byte must never panic.
fn capture(exe: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new(exe)
        .args(args)
        .output()
        .with_context(|| format!("starting {}", exe.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "{} exited {}: {}",
            exe.display(),
            output.status,
            stderr.trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn file_arg(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| anyhow!("path is not valid text: {}", path.display()))
}

/// Duration, chapter count and chapter starts of one Matroska file.
pub fn facts_for(path: &Path, tools: &Tools) -> Result<TitleFacts> {
    let mkvmerge = tools
        .get("mkvmerge")
        .ok_or_else(|| anyhow!("mkvmerge not found"))?;
    let mkvextract = tools
        .get("mkvextract")
        .ok_or_else(|| anyhow!("mkvextract not found"))?;
    let json = capture(mkvmerge, &["-J", file_arg(path)?])?;
    let duration = parse_duration_seconds(&json)?;
    let dump = capture(mkvextract, &["chapters", "-s", file_arg(path)?])?;
    let chapter_start = parse_chapter_starts(&dump);
    Ok(TitleFacts {
        duration,
        chapters: chapter_start.len(),
        chapter_start,
    })
}

/// Subtitle tracks of one Matroska file.
pub fn subtitle_tracks(path: &Path, tools: &Tools) -> Result<Vec<SubtitleTrack>> {
    let mkvmerge = tools
        .get("mkvmerge")
        .ok_or_else(|| anyhow!("mkvmerge not found"))?;
    let json = capture(mkvmerge, &["-J", file_arg(path)?])?;
    parse_subtitle_tracks(&json)
}

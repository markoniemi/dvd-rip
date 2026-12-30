//! Single-title arithmetic: lengths, chapter blocks and the comparisons that
//! decide whether two titles are the same content. Pure. Ported from the helper
//! functions of `Scripts/NameEpisodes.ps1` (lines 127-259 and 96-98).
//!
//! Chapter numbers are 1-based, as in the script and in `mkvmerge --split`.

use crate::config::Config;
use crate::mkv::TitleFacts;
use crate::naming::EpisodeTag;

/// A title on the disc as the classifier sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Title {
    pub name: String,
    /// Size on disk; compared when two titles may be the same rip.
    pub len_bytes: u64,
    pub facts: TitleFacts,
    /// `Some` when the file is already named `E##` or `E##-E##`.
    pub tag: Option<EpisodeTag>,
}

/// The configured limits, in seconds, and the tolerance on duration matches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub min_episode: f64,
    pub max_episode: f64,
    pub multi_ratio: f64,
    pub tolerance: f64,
}

/// Chapter marks are compared to within this many seconds.
const MARK_SLACK: f64 = 0.5;
/// Two rips of one title agree on length to within this many seconds...
const SAME_TITLE_DURATION: f64 = 1.0;
/// ...and on size to within this fraction of the larger file.
const SAME_TITLE_SIZE: f64 = 0.01;

impl Thresholds {
    pub fn from_config(cfg: &Config) -> Self {
        Self {
            min_episode: f64::from(cfg.min_episode_seconds),
            max_episode: f64::from(cfg.max_episode_seconds),
            multi_ratio: cfg.multi_episode_ratio,
            tolerance: f64::from(cfg.duration_tolerance_seconds),
        }
    }

    pub fn is_episode_length(&self, seconds: f64) -> bool {
        seconds >= self.min_episode && seconds <= self.max_episode
    }
}

/// Splits `chapters` into `count` equal blocks, returning the 1-based chapter
/// each block after the first starts at. `None` when they don't divide evenly.
pub fn uniform_chapter_split(chapters: usize, count: usize) -> Option<Vec<usize>> {
    if count < 2 || chapters < count || chapters % count != 0 {
        return None;
    }
    let per = chapters / count;
    Some((1..count).map(|i| i * per + 1).collect())
}

/// Start of a 1-based chapter. A chapter that doesn't exist reads as the end of
/// the title, so a bad split degrades to a zero-length block instead of a panic.
fn chapter_start(f: &TitleFacts, chapter: usize) -> f64 {
    f.chapter_start
        .get(chapter.saturating_sub(1))
        .copied()
        .unwrap_or(f.duration)
}

/// `(start, end)` in seconds of each block that begins at these 1-based chapters.
/// Each block ends where the next begins, and the last ends at the title's end.
fn block_spans(f: &TitleFacts, starts: &[usize]) -> Vec<(f64, f64)> {
    (0..starts.len())
        .map(|i| {
            let start = chapter_start(f, starts[i]);
            let end = match starts.get(i + 1) {
                Some(&next) => chapter_start(f, next),
                None => f.duration,
            };
            (start, end)
        })
        .collect()
}

/// The blocks a split makes: the first begins at chapter 1, and each chapter in
/// `split_at` begins the next.
fn starts_of_split(split_at: &[usize]) -> Vec<usize> {
    std::iter::once(1).chain(split_at.iter().copied()).collect()
}

/// Lengths of the blocks that begin at these 1-based chapters.
pub fn lengths_from_starts(f: &TitleFacts, starts: &[usize]) -> Vec<f64> {
    block_spans(f, starts)
        .into_iter()
        .map(|(start, end)| end - start)
        .collect()
}

/// Lengths of the blocks a split at these chapters would produce.
pub fn block_lengths(f: &TitleFacts, split_at: &[usize]) -> Vec<f64> {
    lengths_from_starts(f, &starts_of_split(split_at))
}

/// One block of a Play All, once its split points are known. `marks` are the
/// chapter marks inside the block, rebased to start at zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub index: usize,
    pub first_ch: usize,
    pub last_ch: usize,
    pub chapters: usize,
    pub duration: f64,
    pub marks: Vec<f64>,
}

/// The blocks of a Play All split at these chapters.
pub fn play_all_blocks(f: &TitleFacts, split_at: &[usize]) -> Vec<Block> {
    let starts = starts_of_split(split_at);
    (0..starts.len())
        .map(|i| {
            let first_ch = starts[i];
            let last_ch = match starts.get(i + 1) {
                Some(&next) => next - 1,
                None => f.chapters,
            };
            let start = chapter_start(f, first_ch);
            let end = match starts.get(i + 1) {
                Some(&next) => chapter_start(f, next),
                None => f.duration,
            };
            Block {
                index: i,
                first_ch,
                last_ch,
                chapters: (last_ch + 1).saturating_sub(first_ch),
                duration: end - start,
                marks: (first_ch..=last_ch)
                    .map(|ch| chapter_start(f, ch) - start)
                    .collect(),
            }
        })
        .collect()
}

/// Is `b` the same title ripped twice? Episodes of one series run to nearly
/// identical lengths, so matching durations and chapter counts prove nothing
/// alone: the chapter marks must line up and the files must come out the same
/// size.
pub fn same_title(a: &Title, b: &Title) -> bool {
    let (fa, fb) = (&a.facts, &b.facts);
    if fa.chapters != fb.chapters {
        return false;
    }
    if (fa.duration - fb.duration).abs() > SAME_TITLE_DURATION {
        return false;
    }
    if a.len_bytes == 0 || b.len_bytes == 0 {
        return false;
    }
    let biggest = a.len_bytes.max(b.len_bytes) as f64;
    if a.len_bytes.abs_diff(b.len_bytes) as f64 / biggest > SAME_TITLE_SIZE {
        return false;
    }
    fa.chapter_start
        .iter()
        .zip(&fb.chapter_start)
        .all(|(x, y)| (x - y).abs() <= MARK_SLACK)
}

/// Is this title the same content as one block of a Play All? Length and chapter
/// count prove nothing alone, so the marks within the block must line up too.
/// File size can't be compared: the block hasn't been cut out yet.
pub fn same_block(f: &TitleFacts, block: &Block, tolerance: f64) -> bool {
    if f.chapters != block.chapters {
        return false;
    }
    if (f.duration - block.duration).abs() > tolerance {
        return false;
    }
    block.marks.iter().enumerate().all(|(i, mark)| {
        f.chapter_start
            .get(i)
            .is_some_and(|start| (start - mark).abs() <= MARK_SLACK)
    })
}

/// Does `item` hold `parts` one after another? Proved from the chapter marks, not
/// from chapter counts: a title ripped on its own can carry a last mark a fraction
/// before its end, so counts alone miss the run. Returns the 1-based chapters to
/// cut at, or `None`.
pub fn find_contained_run(
    item: &TitleFacts,
    parts: &[&TitleFacts],
    tolerance: f64,
) -> Option<Vec<usize>> {
    if parts.len() < 2 {
        return None;
    }
    let marks = &item.chapter_start;
    let mut offset = 0.0;
    let mut split_at = Vec::new();
    let mut at = 0usize;

    for part in parts {
        // Where this part begins inside the suspect: a chapter mark has to sit
        // there, or the join isn't a chapter boundary.
        if offset > 0.0 {
            at = marks.iter().position(|m| (m - offset).abs() <= tolerance)?;
            split_at.push(at + 1);
        }

        // Every mark of the part must appear in the suspect, shifted to where the
        // part begins. Measured from the mark just found, so the half-second slack
        // at each join doesn't accumulate.
        for mark in &part.chapter_start {
            if *mark >= part.duration - 1.0 {
                continue; // the tail chapter at the join
            }
            let want = marks.get(at).copied().unwrap_or(0.0) + mark;
            if !marks.iter().any(|m| (m - want).abs() <= MARK_SLACK) {
                return None;
            }
        }
        offset += part.duration;
    }

    if (offset - item.duration).abs() > tolerance {
        return None;
    }
    Some(split_at)
}

/// `hh:mm:ss` of a length in seconds, as the script prints it.
pub fn format_length(seconds: f64) -> String {
    let total = (seconds * 1000.0).round() as i64 / 1000;
    format!(
        "{:02}:{:02}:{:02}",
        (total / 3600) % 24,
        (total / 60) % 60,
        total % 60
    )
}

//! Classification: which titles are episodes, Play Alls, duplicates or things the
//! rules can't place. Pure. Ported from `Scripts/NameEpisodes.ps1` lines 435-673
//! and 677-693, keeping the order of the passes, because later passes read what
//! earlier ones set.

use super::facts::{
    block_lengths, find_contained_run, format_length, lengths_from_starts, play_all_blocks,
    same_block, same_title, uniform_chapter_split, Thresholds, Title,
};
use crate::mkv::TitleFacts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Episode,
    PlayAll,
    Duplicate,
    Unknown,
}

/// One title plus everything the passes have worked out about it.
#[derive(Debug, Clone)]
pub struct Item {
    pub title: Title,
    pub kind: Option<Kind>,
    pub evidence: String,
    /// Episode numbers this title covers.
    pub episodes: Vec<u32>,
    /// For a Play All: the names of the titles it is made of.
    pub covers: Vec<String>,
    /// For a Play All found by anchor: episodes beyond the anchored one.
    pub extra: u32,
    /// For a Play All: the 1-based chapters to cut at.
    pub split_at: Vec<usize>,
}

impl Item {
    fn new(title: Title) -> Self {
        Self {
            title,
            kind: None,
            evidence: String::new(),
            episodes: Vec::new(),
            covers: Vec::new(),
            extra: 0,
            split_at: Vec::new(),
        }
    }

    pub fn is_kind(&self, kind: Kind) -> bool {
        self.kind == Some(kind)
    }

    /// Named as a range such as `E01-E03`.
    fn is_range(&self) -> bool {
        self.title.tag.as_ref().is_some_and(|t| t.last > t.first)
    }

    fn is_named_single(&self) -> bool {
        self.title.tag.as_ref().is_some_and(|t| t.first == t.last)
    }
}

/// The result of classifying a season's titles, before numbering.
#[derive(Debug, Clone)]
pub struct Classification {
    pub items: Vec<Item>,
    pub warnings: Vec<String>,
}

/// Classifies titles given in the order they should be considered (title order).
pub fn classify(titles: &[Title], t: &Thresholds) -> Classification {
    let mut items: Vec<Item> = titles.iter().cloned().map(Item::new).collect();
    let mut warnings = Vec::new();

    name_ranges(&mut items, t);
    check_named_singles(&mut items, t, &mut warnings);
    mark_duplicates(&mut items);
    play_all_by_run(&mut items, t);
    play_all_by_sum(&mut items, t);
    play_all_by_anchor(&mut items, t);
    episode_from_play_all(&mut items, t);
    // The median is taken once, before the length pass, and both the length
    // checks and the named-single doubts use that same value.
    let median = median_episode_length(&items, t);
    classify_by_length(&mut items, t, median);
    doubt_named_singles(&items, t, median, &mut warnings);

    Classification { items, warnings }
}

fn join_names(names: &[String]) -> String {
    names.join(" + ")
}

fn join_chapters(chapters: &[usize]) -> String {
    chapters
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn all_episode_length(lengths: &[f64], t: &Thresholds) -> bool {
    lengths.iter().all(|l| t.is_episode_length(*l))
}

/// The 1-based chapter after the first mark that sits `target` seconds into the
/// title, or `None`.
fn anchor_at_head(f: &TitleFacts, target: f64, tolerance: f64) -> Option<usize> {
    (1..f.chapter_start.len())
        .find(|&c| (f.chapter_start[c] - target).abs() <= tolerance)
        .map(|c| c + 1)
}

/// The 1-based chapter after the mark that leaves exactly `other` at the end of
/// the title, provided the chapters after it match `other`'s count.
fn anchor_at_tail(f: &TitleFacts, other: &TitleFacts, tolerance: f64) -> Option<usize> {
    (1..f.chapter_start.len())
        .find(|&c| {
            ((f.duration - f.chapter_start[c]) - other.duration).abs() <= tolerance
                && f.chapters - c == other.chapters
        })
        .map(|c| c + 1)
}

struct RangeSplit {
    split_at: Vec<usize>,
    why: String,
}

/// The "even split" note appended to a reason when the chosen split differs
/// from the even one.
fn uniform_note(uniform: Option<&[usize]>, fits: bool, split: &[usize]) -> String {
    match uniform {
        Some(u) if fits && u != split => format!(
            ", so ch {} rather than an even ch {}",
            join_chapters(split),
            join_chapters(u)
        ),
        _ => String::new(),
    }
}

/// Where to cut a file named for a range of `count` episodes. An anchor from
/// another title is tried before an even division of the chapters.
fn range_split(items: &[Item], k: usize, count: usize, t: &Thresholds) -> Option<RangeSplit> {
    if count < 2 {
        return None;
    }
    let f = &items[k].title.facts;
    let uniform = uniform_chapter_split(f.chapters, count);
    let uniform_fits = uniform
        .as_deref()
        .is_some_and(|u| all_episode_length(&block_lengths(f, u), t));
    let uniform_ref = uniform.as_deref();

    for (o, other) in items.iter().enumerate() {
        if o == k || other.title.facts.chapters >= f.chapters {
            continue;
        }
        // A chapter starting where `other` ends: this file opens with all of it.
        let Some(anchor) = anchor_at_head(f, other.title.facts.duration, t.tolerance) else {
            continue;
        };
        let rest = f.chapters - (anchor - 1);
        if rest % (count - 1) != 0 {
            continue;
        }
        let per = rest / (count - 1);
        let split_at: Vec<usize> = (0..count - 1).map(|b| anchor + b * per).collect();
        if !all_episode_length(&block_lengths(f, &split_at), t) {
            continue;
        }
        let why = format!(
            "chapter {anchor} starts where {} ends{}",
            other.title.name,
            uniform_note(uniform_ref, uniform_fits, &split_at)
        );
        return Some(RangeSplit { split_at, why });
    }

    // The same evidence from the other end: a mark with `other`'s length left
    // after it means this file ends with all of `other`.
    for (o, other) in items.iter().enumerate() {
        if o == k || other.title.facts.chapters >= f.chapters {
            continue;
        }
        let Some(anchor) = anchor_at_tail(f, &other.title.facts, t.tolerance) else {
            continue;
        };
        let front = anchor - 1;
        if front % (count - 1) != 0 {
            continue;
        }
        let per = front / (count - 1);
        let split_at: Vec<usize> = (1..count).map(|i| 1 + i * per).collect();
        if !all_episode_length(&block_lengths(f, &split_at), t) {
            continue;
        }
        let why = format!(
            "it ends with the whole of {}, which starts at chapter {anchor}{}",
            other.title.name,
            uniform_note(uniform_ref, uniform_fits, &split_at)
        );
        return Some(RangeSplit { split_at, why });
    }

    if uniform_fits {
        return uniform.map(|split_at| RangeSplit {
            why: format!("{} chapters divide evenly into {count}", f.chapters),
            split_at,
        });
    }
    None
}

/// Pass A: a file already named `E##-E##` takes its range as given, and its
/// episode-by-episode boundaries are worked out where the arithmetic can.
fn name_ranges(items: &mut [Item], t: &Thresholds) {
    for k in 0..items.len() {
        let Some(tag) = items[k].title.tag.clone() else {
            continue;
        };
        items[k].kind = Some(if tag.last > tag.first {
            Kind::PlayAll
        } else {
            Kind::Episode
        });
        items[k].episodes = (tag.first..=tag.last).collect();
        items[k].evidence = format!("already named {}", tag.tag);

        if tag.last > tag.first {
            let count = (tag.last - tag.first + 1) as usize;
            let chapters = items[k].title.facts.chapters;
            match range_split(items, k, count, t) {
                None => items[k].evidence.push_str(&format!(
                    "; {chapters} chapters don't resolve into {count} episode-length blocks"
                )),
                Some(rs) => record_range_split(&mut items[k], rs),
            }
        }
    }
}

/// Records where a named range file is cut, and the length of each piece, as evidence.
fn record_range_split(item: &mut Item, rs: RangeSplit) {
    let lengths = block_lengths(&item.title.facts, &rs.split_at);
    let formatted: Vec<String> = lengths.iter().map(|l| format_length(*l)).collect();
    item.evidence.push_str(&format!(
        "; {}, cut at ch {} = {}",
        rs.why,
        join_chapters(&rs.split_at),
        formatted.join(" + ")
    ));
    item.split_at = rs.split_at;
}

/// Is `other` a title that a Play All starting at `k` can be built from?
/// Play Alls and duplicates never count as parts of another Play All.
fn play_all_parts(items: &[Item], k: usize) -> Vec<usize> {
    (0..items.len())
        .filter(|&o| {
            o != k
                && !items[o].is_kind(Kind::PlayAll)
                && !items[o].is_kind(Kind::Duplicate)
                && !items[o].is_range()
        })
        .collect()
}

/// The first run of consecutive other titles that `k` holds mark for mark,
/// as the titles in the run and the chapters to cut at.
fn find_play_all_run(items: &[Item], k: usize, t: &Thresholds) -> Option<(Vec<usize>, Vec<usize>)> {
    let others = play_all_parts(items, k);
    for i in 0..others.len() {
        for j in i + 1..others.len() {
            let run = &others[i..=j];
            let parts: Vec<&TitleFacts> = run.iter().map(|&o| &items[o].title.facts).collect();
            if let Some(split) = find_contained_run(&items[k].title.facts, &parts, t.tolerance) {
                return Some((run.to_vec(), split));
            }
        }
    }
    None
}

/// Pass B: a single `E##` name is checked against the other titles, and dropped
/// if the chapter marks show it is really a Play All.
fn check_named_singles(items: &mut [Item], t: &Thresholds, warnings: &mut Vec<String>) {
    for k in 0..items.len() {
        if !items[k].is_named_single() {
            continue;
        }
        let Some(tag) = items[k].title.tag.clone() else {
            continue;
        };
        let Some((run, split)) = find_play_all_run(items, k, t) else {
            continue;
        };
        let covers: Vec<String> = run.iter().map(|&o| items[o].title.name.clone()).collect();
        let joined = join_names(&covers);

        items[k].kind = Some(Kind::PlayAll);
        items[k].evidence = format!(
            "named {}, but holds {joined} mark for mark - a Play All, not one episode",
            tag.tag
        );
        warnings.push(format!(
            "{} is not episode {}: it holds {joined}, cut at ch {}. Episode {:02} is free again.",
            items[k].title.name,
            tag.first,
            join_chapters(&split),
            tag.first
        ));
        items[k].covers = covers;
        items[k].split_at = split;
        items[k].episodes = Vec::new();
    }
}

/// Pass C: an unnamed title with the same marks and size as one already seen is
/// a duplicate. An `E##`-named title always wins, so the unnamed copy is parked.
fn mark_duplicates(items: &mut [Item]) {
    for k in 0..items.len() {
        if items[k].title.tag.is_some() {
            continue;
        }
        for o in 0..items.len() {
            if o == k || items[o].is_kind(Kind::Duplicate) {
                continue;
            }
            if !same_title(&items[k].title, &items[o].title) {
                continue;
            }
            if items[o].title.tag.is_some() || o < k {
                items[k].kind = Some(Kind::Duplicate);
                items[k].evidence =
                    format!("same chapter marks and size as {}", items[o].title.name);
                break;
            }
        }
    }
}

fn unclassified(items: &[Item]) -> Vec<usize> {
    (0..items.len())
        .filter(|&k| items[k].kind.is_none())
        .collect()
}

/// Play All, rule 1: a run of other titles end to end, proved mark for mark.
/// Tried before the count-based rules, which a last mark a fraction early throws off.
fn play_all_by_run(items: &mut [Item], t: &Thresholds) {
    for k in unclassified(items) {
        let Some((run, split)) = find_play_all_run(items, k, t) else {
            continue;
        };
        items[k].kind = Some(Kind::PlayAll);
        items[k].covers = run.iter().map(|&o| items[o].title.name.clone()).collect();
        items[k].evidence = format!("holds {} mark for mark", join_names(&items[k].covers));
        items[k].split_at = split;
    }
}

/// Play All, rule 2: the duration and chapter count equal a run of other titles.
fn play_all_by_sum(items: &mut [Item], t: &Thresholds) {
    let candidates = unclassified(items);
    for &k in &candidates {
        if items[k].kind.is_some() {
            continue;
        }
        let others: Vec<usize> = candidates.iter().copied().filter(|&o| o != k).collect();
        'runs: for i in 0..others.len() {
            let (mut sum_dur, mut sum_ch) = (0.0, 0usize);
            for j in i..others.len() {
                sum_dur += items[others[j]].title.facts.duration;
                sum_ch += items[others[j]].title.facts.chapters;
                if j == i {
                    continue; // a run of one is just the title itself
                }
                let target = &items[k].title.facts;
                if (sum_dur - target.duration).abs() <= t.tolerance && sum_ch == target.chapters {
                    let run = &others[i..=j];
                    let parts: Vec<String> =
                        run.iter().map(|&o| items[o].title.name.clone()).collect();
                    let mut offset = 0;
                    let mut split_at = Vec::new();
                    for &o in &others[i..j] {
                        offset += items[o].title.facts.chapters;
                        split_at.push(offset + 1);
                    }
                    items[k].kind = Some(Kind::PlayAll);
                    items[k].evidence = format!("length and chapters equal {}", join_names(&parts));
                    items[k].covers = parts;
                    items[k].split_at = split_at;
                    break 'runs;
                }
            }
        }
    }
}

/// Play All, rule 3: a chapter mark where another title ends, so the title opens
/// with all of it. The rest is divided into equal blocks, all of which must come
/// out episode-length.
fn play_all_by_anchor(items: &mut [Item], t: &Thresholds) {
    for k in unclassified(items) {
        if t.is_episode_length(items[k].title.facts.duration) {
            continue; // just a long episode
        }
        for o in 0..items.len() {
            if o == k || items[o].is_kind(Kind::Duplicate) {
                continue;
            }
            if items[o].title.facts.duration >= items[k].title.facts.duration {
                continue;
            }
            let f = &items[k].title.facts;
            let Some(anchor) = anchor_at_head(f, items[o].title.facts.duration, t.tolerance) else {
                continue;
            };
            let rest = f.chapters - (anchor - 1);

            // How many episodes fill the remainder? More than one count can fit;
            // say so rather than pick one.
            let mut readings: Vec<(usize, Vec<usize>, Vec<f64>)> = Vec::new();
            for count in 1..=6usize {
                if rest % count != 0 {
                    continue;
                }
                let per = rest / count;
                let bounds: Vec<usize> = (0..count).map(|b| anchor + b * per).collect();
                let lengths = lengths_from_starts(f, &bounds);
                if all_episode_length(&lengths, t) {
                    readings.push((count, bounds, lengths));
                }
            }
            if readings.is_empty() {
                continue;
            }

            let other_name = items[o].title.name.clone();
            if readings.len() > 1 {
                let options: Vec<String> = readings
                    .iter()
                    .map(|(count, _, lengths)| {
                        let formatted: Vec<String> =
                            lengths.iter().map(|l| format_length(*l)).collect();
                        format!("{}x{}ch ({})", count, rest / count, formatted.join("+"))
                    })
                    .collect();
                items[k].kind = Some(Kind::Unknown);
                items[k].evidence = format!(
                    "starts with {other_name} at chapter {anchor}, but the remaining {rest} chapters fit several readings: {} - rename it E<first>-E<last>.mkv to settle it",
                    options.join(" | ")
                );
                break;
            }

            let (count, bounds, _) = readings.swap_remove(0);
            // `bounds` are the block starts here; the first one is the anchor.
            items[k].kind = Some(Kind::PlayAll);
            items[k].evidence = format!(
                "starts with {other_name} (chapter {anchor} at {}), then {count} x {} ch",
                format_length(items[o].title.facts.duration),
                rest / count
            );
            items[k].covers = vec![other_name];
            items[k].extra = count as u32;
            items[k].split_at = bounds.into_iter().filter(|&b| b > 1).collect();
            break;
        }
    }
}

/// A Play All's blocks, one of which may be the standalone rip of an episode it
/// holds. That standalone title is an episode of the block's number.
fn episode_from_play_all(items: &mut [Item], t: &Thresholds) {
    let play_alls: Vec<usize> = (0..items.len())
        .filter(|&p| {
            items[p].is_kind(Kind::PlayAll)
                && !items[p].split_at.is_empty()
                && items[p].episodes.len() > 1
        })
        .collect();

    for p in play_alls {
        let blocks = play_all_blocks(&items[p].title.facts, &items[p].split_at);
        if blocks.len() != items[p].episodes.len() {
            continue;
        }
        for k in unclassified(items) {
            let Some(block) = blocks
                .iter()
                .find(|b| same_block(&items[k].title.facts, b, t.tolerance))
            else {
                continue;
            };
            let ep = items[p].episodes[block.index];
            items[k].kind = Some(Kind::Episode);
            items[k].episodes = vec![ep];
            items[k].evidence = format!(
                "chapters {}-{} of {}, mark for mark - that block is E{ep:02}",
                block.first_ch, block.last_ch, items[p].title.name
            );
        }
    }
}

/// The length to judge "too long to be one episode" against: the median of the
/// episodes already pinned down, else of the episode-length titles still open.
fn median_episode_length(items: &[Item], t: &Thresholds) -> Option<f64> {
    let mut lengths: Vec<f64> = items
        .iter()
        .filter(|i| i.is_kind(Kind::Episode))
        .map(|i| i.title.facts.duration)
        .collect();
    if lengths.is_empty() {
        lengths = items
            .iter()
            .filter(|i| i.kind.is_none() && t.is_episode_length(i.title.facts.duration))
            .map(|i| i.title.facts.duration)
            .collect();
    }
    if lengths.is_empty() {
        return None;
    }
    lengths.sort_by(f64::total_cmp);
    Some(lengths[lengths.len() / 2])
}

/// Whatever is left: episode-length titles are episodes, unless they are far
/// longer or far shorter than the episodes around them. Anything else is left alone.
fn classify_by_length(items: &mut [Item], t: &Thresholds, median: Option<f64>) {
    for k in unclassified(items) {
        let dur = items[k].title.facts.duration;
        if !t.is_episode_length(dur) {
            items[k].kind = Some(Kind::Unknown);
            items[k].evidence = format!(
                "{} is outside episode length, and no run of titles adds up to it",
                format_length(dur)
            );
            continue;
        }
        if let Some(m) = median {
            if dur > m * t.multi_ratio {
                items[k].kind = Some(Kind::Unknown);
                items[k].evidence = format!(
                    "{} is {:.1}x the {} typical episode here, and no Play All reading fits - rename it by hand: E<nn>.mkv if it really is one episode (a special, a feature-length finale), E<first>-E<last>.mkv if it holds several",
                    format_length(dur),
                    dur / m,
                    format_length(m)
                );
                continue;
            }
            if dur < m / t.multi_ratio {
                items[k].kind = Some(Kind::Unknown);
                items[k].evidence = format!(
                    "{} is {:.1}x the {} typical episode here - a bonus feature rather than an episode. Name it E<nn>.mkv by hand if it really is one, or move it out of the folder",
                    format_length(dur),
                    dur / m,
                    format_length(m)
                );
                continue;
            }
        }
        items[k].kind = Some(Kind::Episode);
    }
}

/// Warnings about named singles the arithmetic can doubt but not disprove. Nothing
/// is moved on the strength of these.
fn doubt_named_singles(
    items: &[Item],
    t: &Thresholds,
    median: Option<f64>,
    warnings: &mut Vec<String>,
) {
    let named: Vec<usize> = (0..items.len())
        .filter(|&k| items[k].is_kind(Kind::Episode) && items[k].is_named_single())
        .collect();

    for (pos, &k) in named.iter().enumerate() {
        let dur = items[k].title.facts.duration;
        if let Some(m) = median {
            if dur < m / t.multi_ratio {
                warnings.push(format!(
                    "{} is only {}, against {} for a typical episode here - check it is an episode and not a bonus feature.",
                    items[k].title.name,
                    format_length(dur),
                    format_length(m)
                ));
            }
        }
        for &o in &named[pos + 1..] {
            if !same_title(&items[k].title, &items[o].title) {
                continue;
            }
            warnings.push(format!(
                "{} and {} are the same title - same chapter marks, same size. One of those two numbers is wrong.",
                items[k].title.name, items[o].title.name
            ));
        }
    }
}

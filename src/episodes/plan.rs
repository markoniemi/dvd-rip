//! Numbering and targets: which episode number each title gets, where it goes, and
//! what the plan leaves out. Pure. Ported from `Scripts/NameEpisodes.ps1` lines
//! 695-860.

use super::rules::{Classification, Item, Kind};
use std::collections::BTreeSet;
use std::path::Path;

/// What the plan does with one title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Not touched; the reason is the title's evidence.
    LeftAlone(String),
    /// Already at its target name.
    AlreadyCorrect,
    /// Renamed to this path, relative to the season folder.
    Rename(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub name: String,
    pub kind: Kind,
    pub evidence: String,
    pub episodes: Vec<u32>,
    /// Where the title goes, relative to the season folder, if it has a target.
    pub target: Option<String>,
    pub step: Step,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub items: Vec<Planned>,
    /// The check list: classification warnings, then any gap in the numbering.
    pub warnings: Vec<String>,
}

/// Builds the plan. `index` is the first episode number for unnumbered titles;
/// 0 means continue from the highest number already in use. `tolerance` is the
/// duration tolerance in seconds, as in the classifier.
pub fn plan(classification: Classification, index: u32, tolerance: f64) -> Plan {
    let Classification {
        mut items,
        mut warnings,
    } = classification;
    number_episodes(&mut items, index, tolerance);
    let planned = targets(&mut items);
    if let Some(gap) = gap_warning(&planned) {
        warnings.push(gap);
    }
    Plan {
        items: planned,
        warnings,
    }
}

fn number_episodes(items: &mut [Item], index: u32, tolerance: f64) {
    let mut taken: BTreeSet<u32> = items
        .iter()
        .flat_map(|i| i.episodes.iter().copied())
        .collect();
    let mut next = if index > 0 {
        index
    } else {
        taken.iter().next_back().map_or(1, |max| max + 1)
    };

    // Unnumbered episodes take the next free number, in title order.
    for item in items.iter_mut() {
        if !item.is_kind(Kind::Episode) || !item.episodes.is_empty() {
            continue;
        }
        while taken.contains(&next) {
            next += 1;
        }
        item.episodes = vec![next];
        taken.insert(next);
        next += 1;
    }

    for k in 0..items.len() {
        if items[k].is_kind(Kind::PlayAll) && items[k].episodes.is_empty() {
            assign_play_all(items, k, &mut taken, &mut next);
        }
    }

    number_unknown_runs(items, tolerance);
}

/// A Play All found by rule 1 or 2 covers the titles it is made of, so its episode
/// span comes from theirs and not from the counter.
fn assign_play_all(items: &mut [Item], k: usize, taken: &mut BTreeSet<u32>, next: &mut u32) {
    let blocks = if items[k].split_at.is_empty() {
        0
    } else {
        items[k].split_at.len() + 1
    };
    if blocks < 2 || items[k].covers.is_empty() {
        items[k].kind = Some(Kind::Unknown);
        items[k]
            .evidence
            .push_str(" (couldn't work out which episodes it holds)");
        return;
    }

    let mut covered: Vec<u32> = Vec::new();
    for name in &items[k].covers {
        if let Some(source) = items.iter().find(|i| &i.title.name == name) {
            covered.extend(source.episodes.iter().copied());
        }
    }
    let Some(&first) = covered.iter().min() else {
        items[k].kind = Some(Kind::Unknown);
        items[k]
            .evidence
            .push_str(" (the titles it holds have no episode numbers)");
        return;
    };

    // Anchor rule: it runs `extra` episodes on past its anchored title, and those
    // episodes exist nowhere else, so their numbers are reserved.
    if items[k].extra > 0 {
        covered = (first..=first + items[k].extra).collect();
    }
    covered.sort_unstable();
    for &ep in &covered {
        taken.insert(ep);
        if ep >= *next {
            *next = ep + 1;
        }
    }
    items[k].episodes = covered;
}

/// A long title the earlier rules couldn't place may still be a Play All of episodes
/// that now have numbers, including ones named on an earlier disc. Check runs of
/// numbered episodes against its length and chapter count.
fn number_unknown_runs(items: &mut [Item], tolerance: f64) {
    let mut numbered: Vec<usize> = (0..items.len())
        .filter(|&i| items[i].is_kind(Kind::Episode) && items[i].episodes.len() == 1)
        .collect();
    numbered.sort_by_key(|&i| items[i].episodes[0]);

    let unknowns: Vec<usize> = (0..items.len())
        .filter(|&i| items[i].is_kind(Kind::Unknown))
        .collect();

    for k in unknowns {
        'runs: for i in 0..numbered.len() {
            let (mut sum_dur, mut sum_ch) = (0.0, 0usize);
            for j in i..numbered.len() {
                // The run has to be consecutive episodes, not any old selection.
                if j > i && items[numbered[j]].episodes[0] != items[numbered[j - 1]].episodes[0] + 1
                {
                    break;
                }
                sum_dur += items[numbered[j]].title.facts.duration;
                sum_ch += items[numbered[j]].title.facts.chapters;
                if j == i {
                    continue;
                }
                let target = &items[k].title.facts;
                if (sum_dur - target.duration).abs() > tolerance || sum_ch != target.chapters {
                    continue;
                }

                let run = &numbered[i..=j];
                let covers: Vec<String> =
                    run.iter().map(|&n| items[n].title.name.clone()).collect();
                let first = items[numbered[i]].episodes[0];
                let last = items[numbered[j]].episodes[0];
                let mut offset = 0;
                let mut split_at = Vec::new();
                for &n in &numbered[i..j] {
                    offset += items[n].title.facts.chapters;
                    split_at.push(offset + 1);
                }
                let item = &mut items[k];
                item.kind = Some(Kind::PlayAll);
                item.episodes = (first..=last).collect();
                item.evidence = format!("length and chapters equal {}", covers.join(" + "));
                item.covers = covers;
                item.split_at = split_at;
                break 'runs;
            }
        }
    }
}

/// Each title's target, and whether it needs renaming at all.
fn targets(items: &mut [Item]) -> Vec<Planned> {
    let singles: Vec<u32> = items
        .iter()
        .filter(|i| i.is_kind(Kind::Episode))
        .map(|i| i.episodes[0])
        .collect();

    for item in items.iter_mut() {
        if !item.is_kind(Kind::PlayAll) || item.episodes.is_empty() {
            continue;
        }
        // Every episode it holds also exists on its own: it is redundant and moves aside.
        if item.episodes.iter().all(|ep| singles.contains(ep)) {
            item.split_at.clear();
            item.evidence
                .push_str("; every episode in it exists on its own");
        }
    }

    items
        .iter()
        .map(|item| planned_for(item, &singles))
        .collect()
}

/// A duplicate is parked in `_extra` under its own name with `_duplicate` added.
fn duplicate_target(name: &str) -> String {
    let base = Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    format!("_extra\\{base}_duplicate.mkv")
}

fn planned_for(item: &Item, singles: &[u32]) -> Planned {
    let name = item.title.name.clone();
    let kind = item.kind.unwrap_or(Kind::Unknown);
    let target = match kind {
        Kind::Episode => item.episodes.first().map(|ep| format!("E{ep:02}.mkv")),
        Kind::Duplicate => Some(duplicate_target(&name)),
        Kind::PlayAll => play_all_target(item, singles),
        Kind::Unknown => None,
    };
    let step = match (&kind, &target) {
        (Kind::Unknown, _) => Step::LeftAlone(item.evidence.clone()),
        (_, None) => Step::LeftAlone(format!(
            "classified {kind:?} but no name was worked out for it"
        )),
        (_, Some(t)) if *t == name => Step::AlreadyCorrect,
        (_, Some(t)) => Step::Rename(t.clone()),
    };
    Planned {
        name,
        kind,
        evidence: item.evidence.clone(),
        episodes: item.episodes.clone(),
        target,
        step,
    }
}

/// A Play All with a span that is already on disk as single episodes moves aside.
/// Otherwise it is kept whole under its range name.
fn play_all_target(item: &Item, singles: &[u32]) -> Option<String> {
    let first = *item.episodes.first()?;
    let last = *item.episodes.last()?;
    let tag = format!("E{first:02}-E{last:02}");
    let redundant = item.episodes.iter().all(|ep| singles.contains(ep));
    Some(if redundant {
        format!("_extra\\PlayAll_{tag}.mkv")
    } else {
        format!("{tag}.mkv")
    })
}

/// Numbers that will have no file once the plan has run. A season with a hole in it
/// reads as a missing episode, so say which numbers and what would close the hole.
fn gap_warning(planned: &[Planned]) -> Option<String> {
    let mut will_exist: Vec<u32> = planned
        .iter()
        .filter(|p| p.kind == Kind::Episode)
        .map(|p| p.episodes[0])
        .collect();
    for p in planned.iter().filter(|p| p.kind == Kind::PlayAll) {
        // A Play All kept whole under its range name covers its episodes too.
        let kept_whole = p
            .target
            .as_deref()
            .is_some_and(|t| !t.starts_with("_extra\\"));
        if kept_whole {
            will_exist.extend(p.episodes.iter().copied());
        }
    }
    will_exist.sort_unstable();
    will_exist.dedup();

    let last = *will_exist.last()?;
    let gaps: Vec<u32> = (1..=last).filter(|n| !will_exist.contains(n)).collect();
    if gaps.is_empty() {
        return None;
    }
    let listed: Vec<String> = gaps.iter().map(|g| format!("{g:02}")).collect();
    Some(format!(
        "nothing will be named E{} - the folder would run up to E{last:02} with {} hole{} in it. Leave the gap if that episode is on a disc you haven't ripped yet; otherwise renumber the later files down by hand.",
        listed.join(", E"),
        gaps.len(),
        if gaps.len() == 1 { "" } else { "s" }
    ))
}

//! Episode classification, checked against small synthetic seasons.
//!
//! These cases are hand-built to exercise one rule each, and their expected
//! results were worked out by tracing `Scripts/NameEpisodes.ps1` by hand. The
//! recorded-season fixtures and the side-by-side run against the script still
//! need real folders from `I:\Video`; see the task file.

use dvdrip::episodes::facts::{Thresholds, Title};
use dvdrip::episodes::plan::{plan, Plan, Step};
use dvdrip::episodes::rules::{classify, Kind};
use dvdrip::mkv::TitleFacts;
use dvdrip::naming::episode_tag;

const THRESHOLDS: Thresholds = Thresholds {
    min_episode: 900.0,
    max_episode: 6000.0,
    multi_ratio: 1.8,
    tolerance: 3.0,
};

/// A title with the given duration, chapter starts and size in bytes.
fn title(name: &str, bytes: u64, duration: f64, starts: &[f64]) -> Title {
    let base = name.trim_end_matches(".mkv");
    Title {
        name: name.to_string(),
        len_bytes: bytes,
        facts: TitleFacts {
            duration,
            chapters: starts.len(),
            chapter_start: starts.to_vec(),
        },
        tag: episode_tag(base),
    }
}

fn run(titles: &[Title]) -> Plan {
    plan(classify(titles, &THRESHOLDS), 0, THRESHOLDS.tolerance)
}

fn find<'a>(plan: &'a Plan, name: &str) -> &'a dvdrip::episodes::plan::Planned {
    plan.items
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("no title named {name}"))
}

#[test]
fn plain_episodes_are_numbered_in_title_order() {
    let starts = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let titles = [
        title("S_t01.mkv", 3_000_000_000, 2700.0, &starts),
        title("S_t02.mkv", 3_100_000_000, 2800.0, &starts),
        title("S_t03.mkv", 3_200_000_000, 2900.0, &starts),
    ];
    let plan = run(&titles);

    assert_eq!(find(&plan, "S_t01.mkv").kind, Kind::Episode);
    assert_eq!(find(&plan, "S_t01.mkv").target.as_deref(), Some("E01.mkv"));
    assert_eq!(find(&plan, "S_t02.mkv").target.as_deref(), Some("E02.mkv"));
    assert_eq!(find(&plan, "S_t03.mkv").target.as_deref(), Some("E03.mkv"));
    assert!(plan.warnings.is_empty(), "unexpected: {:?}", plan.warnings);
}

#[test]
fn the_same_title_ripped_twice_is_a_duplicate_parked_in_extra() {
    let same = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let titles = [
        title("D_t01.mkv", 3_000_000_000, 2700.0, &same),
        title("D_t02.mkv", 3_000_000_000, 2700.0, &same),
        title(
            "D_t03.mkv",
            3_200_000_000,
            2900.0,
            &[0.0, 600.0, 1200.0, 1800.0, 2400.0],
        ),
    ];
    let plan = run(&titles);

    let copy = find(&plan, "D_t02.mkv");
    assert_eq!(copy.kind, Kind::Duplicate);
    assert_eq!(copy.target.as_deref(), Some("_extra\\D_t02_duplicate.mkv"));
    assert_eq!(find(&plan, "D_t01.mkv").target.as_deref(), Some("E01.mkv"));
    assert_eq!(find(&plan, "D_t03.mkv").target.as_deref(), Some("E02.mkv"));
}

#[test]
fn a_play_all_made_of_two_episodes_moves_aside_when_both_exist_alone() {
    let t1 = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let mut pa_starts = t1.to_vec();
    pa_starts.extend([2700.0, 3240.0, 3780.0, 4320.0, 4860.0]);
    let titles = [
        title("C_t01.mkv", 3_000_000_000, 2700.0, &t1),
        title("C_t02.mkv", 3_100_000_000, 2800.0, &t1),
        title(
            "C_t03.mkv",
            3_200_000_000,
            2900.0,
            &[0.0, 600.0, 1200.0, 1800.0, 2400.0],
        ),
        title("C_t04.mkv", 6_000_000_000, 5500.0, &pa_starts),
    ];
    let plan = run(&titles);

    let play_all = find(&plan, "C_t04.mkv");
    assert_eq!(play_all.kind, Kind::PlayAll);
    assert_eq!(play_all.episodes, vec![1, 2]);
    assert_eq!(
        play_all.target.as_deref(),
        Some("_extra\\PlayAll_E01-E02.mkv")
    );
    assert_eq!(find(&plan, "C_t01.mkv").target.as_deref(), Some("E01.mkv"));
    assert_eq!(find(&plan, "C_t02.mkv").target.as_deref(), Some("E02.mkv"));
}

#[test]
fn a_range_name_cuts_eighteen_chapters_into_three_even_episodes() {
    // 18 chapters over 2:20 of three 47 minute episodes: an even split at 7 and 13.
    let starts: Vec<f64> = (0..18).map(|i| i as f64 * (8400.0 / 18.0)).collect();
    let titles = [title("E01-E03.mkv", 9_000_000_000, 8400.0, &starts)];
    let plan = run(&titles);

    let range = find(&plan, "E01-E03.mkv");
    assert_eq!(range.kind, Kind::PlayAll);
    assert_eq!(range.episodes, vec![1, 2, 3]);
    assert!(
        range.evidence.contains("cut at ch 7,13"),
        "evidence was: {}",
        range.evidence
    );
    assert_eq!(range.step, Step::AlreadyCorrect);
}

#[test]
fn a_short_bonus_feature_is_left_alone_and_said_so() {
    let starts = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let titles = [
        title("B_t01.mkv", 3_000_000_000, 2700.0, &starts),
        title("B_t02.mkv", 3_100_000_000, 2800.0, &starts),
        title(
            "B_t03.mkv",
            3_200_000_000,
            2900.0,
            &[0.0, 600.0, 1200.0, 1800.0, 2400.0],
        ),
        title("B_t04.mkv", 500_000_000, 1000.0, &[0.0, 500.0]),
    ];
    let plan = run(&titles);

    let bonus = find(&plan, "B_t04.mkv");
    assert_eq!(bonus.kind, Kind::Unknown);
    assert!(
        bonus.evidence.contains("bonus feature"),
        "evidence was: {}",
        bonus.evidence
    );
    assert!(matches!(bonus.step, Step::LeftAlone(_)));
}

#[test]
fn a_title_holding_episodes_in_several_readings_is_left_for_a_human() {
    // The 18 chapters after the anchor fit 2x9, 3x6 and 6x3 episode-length blocks.
    let f_t01 = title("F_t01.mkv", 1_000_000_000, 1000.0, &[0.0, 500.0]);
    let mut starts = vec![0.0, 500.0];
    starts.extend((3..=20).map(|k| 1000.0 + f64::from(k - 3) * 600.0));
    let f_t02 = title("F_t02.mkv", 11_000_000_000, 11000.0, &starts);
    let plan = run(&[f_t01, f_t02]);

    let ambiguous = find(&plan, "F_t02.mkv");
    assert_eq!(ambiguous.kind, Kind::Unknown);
    for reading in ["2x9ch", "3x6ch", "6x3ch"] {
        assert!(
            ambiguous.evidence.contains(reading),
            "missing {reading} in: {}",
            ambiguous.evidence
        );
    }
}

#[test]
fn a_named_single_that_is_really_a_play_all_is_moved_and_its_number_freed() {
    let t1 = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let mut pa_starts = t1.to_vec();
    pa_starts.extend([2700.0, 3240.0, 3780.0, 4320.0, 4860.0]);
    let titles = [
        title("E04.mkv", 6_000_000_000, 5500.0, &pa_starts),
        title("D_t01.mkv", 3_000_000_000, 2700.0, &t1),
        title("D_t02.mkv", 3_100_000_000, 2800.0, &t1),
    ];
    let plan = run(&titles);

    let named = find(&plan, "E04.mkv");
    assert_eq!(named.kind, Kind::PlayAll);
    assert_eq!(named.target.as_deref(), Some("_extra\\PlayAll_E01-E02.mkv"));
    assert!(
        plan.warnings
            .iter()
            .any(|w| w.contains("E04.mkv is not episode 4")
                && w.contains("Episode 04 is free again")),
        "warnings were: {:?}",
        plan.warnings
    );
    assert_eq!(find(&plan, "D_t01.mkv").target.as_deref(), Some("E01.mkv"));
    assert_eq!(find(&plan, "D_t02.mkv").target.as_deref(), Some("E02.mkv"));
}

#[test]
fn a_zero_length_title_is_left_alone_without_panicking() {
    // A file a rip is still writing can reach the classifier as a zero-length title.
    let plan = run(&[title("Z_t01.mkv", 0, 0.0, &[])]);

    let zero = find(&plan, "Z_t01.mkv");
    assert_eq!(zero.kind, Kind::Unknown);
    assert!(zero.evidence.contains("outside episode length"));
}

#[test]
fn a_gap_in_the_numbering_is_named_in_the_check_list() {
    // The second episode is the only one on the disc named E03; E02 is missing.
    let starts = [0.0, 540.0, 1080.0, 1620.0, 2160.0];
    let titles = [
        title("E01.mkv", 3_000_000_000, 2700.0, &starts),
        title(
            "E03.mkv",
            3_100_000_000,
            2800.0,
            &[0.0, 560.0, 1120.0, 1680.0, 2240.0],
        ),
    ];
    let plan = run(&titles);

    assert!(
        plan.warnings
            .iter()
            .any(|w| w.contains("nothing will be named E02")),
        "warnings were: {:?}",
        plan.warnings
    );
}

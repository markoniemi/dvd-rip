//! The rip command's pure rules, tested without a disc: the title table parsed from a
//! recorded `makemkvcon -r info disc:0`, the folder and file names, the staging
//! counter, and the `--index` renames. The rip itself needs a drive and is checked by
//! hand.

mod common;

use common::fixtures_dir;
use dvdrip::cmd_rip::{
    clean_title, disc_label, duration_seconds, folder_name, opening_mode, parse_titles,
    plan_episode_renames, staged_name, title_index, title_table, EpisodeRenames, Rip,
};

fn recorded_info() -> String {
    std::fs::read_to_string(fixtures_dir().join("makemkv-info-downton.txt")).unwrap()
}

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn one_row_per_title_in_id_order() {
    let titles = parse_titles(&recorded_info(), 3600);
    let ids: Vec<u32> = titles.iter().map(|t| t.id).collect();
    assert_eq!(ids, vec![0, 1, 2, 3]);
}

#[test]
fn durations_and_chapters_are_read_as_makemkv_wrote_them() {
    let titles = parse_titles(&recorded_info(), 3600);
    assert_eq!(titles[0].duration, "2:40:35");
    assert_eq!(titles[0].chapters, "18");
    assert_eq!(titles[1].duration, "1:05:37");
    assert_eq!(titles[1].chapters, "6");
}

#[test]
fn minlength_decides_yes_or_no() {
    // Downton S01 disc 1: the two episodes run 1:05 and 0:47, so a one-hour minimum
    // keeps only the first of them.
    let rips: Vec<Rip> = parse_titles(&recorded_info(), 3600)
        .iter()
        .map(|t| t.rip)
        .collect();
    assert_eq!(rips, vec![Rip::Yes, Rip::Yes, Rip::No, Rip::No]);
}

#[test]
fn durations_parse_in_both_forms_and_nothing_else() {
    assert_eq!(duration_seconds("1:10:27"), Some(4227));
    assert_eq!(duration_seconds("3:41"), Some(221));
    assert_eq!(duration_seconds("soon"), None);
    assert_eq!(duration_seconds(""), None);
}

#[test]
fn a_duration_that_does_not_parse_is_unknown_not_zero() {
    let info = "TINFO:5,9,0,\"not a time\"\n";
    let titles = parse_titles(info, 60);
    assert_eq!(titles.len(), 1);
    assert_eq!(titles[0].rip, Rip::Unknown);
    assert_eq!(titles[0].rip.as_str(), "?");
}

#[test]
fn the_label_is_the_second_quoted_field_of_the_drive_line() {
    assert_eq!(disc_label(&recorded_info()).as_deref(), Some("G7_56761D1"));
}

#[test]
fn a_label_with_umlauts_and_a_space_comes_through_intact() {
    // Review-focus item 2: a synthetic disc, since none on hand has these characters.
    let info = "DRV:0,2,999,1,\"DVD+R-DL Drive\",\"Kiki \u{c4}rn \u{d6}l\",\"J:\"\n\
                TINFO:0,16,0,\"\u{c4}rn\"\n";
    let label = disc_label(info).expect("label");
    assert_eq!(label, "Kiki \u{c4}rn \u{d6}l");
    assert_eq!(
        folder_name(None, Some(&label), "x"),
        "Kiki_\u{c4}rn_\u{d6}l"
    );
    let table = title_table(&parse_titles(info, 60));
    assert!(
        table.contains("\u{c4}rn"),
        "the source text must reach titles.txt: {table}"
    );
}

#[test]
fn a_label_with_a_plain_space_becomes_underscores() {
    assert_eq!(
        clean_title("Kikis Delivery Service"),
        "Kikis_Delivery_Service"
    );
}

#[test]
fn illegal_characters_are_removed_from_folder_names() {
    assert_eq!(clean_title("Kiki: The/Crown?"), "Kiki_TheCrown");
}

#[test]
fn the_folder_name_prefers_the_title_then_the_label_then_a_stamp() {
    assert_eq!(
        folder_name(Some("The Crown S01"), Some("IGNORED"), "s"),
        "The_Crown_S01"
    );
    assert_eq!(folder_name(None, Some("DISC_LABEL"), "s"), "DISC_LABEL");
    assert_eq!(
        folder_name(None, None, "20270101_120000"),
        "Movie_20270101_120000"
    );
}

#[test]
fn a_taken_name_gets_the_disc_counter_before_the_title_suffix() {
    let taken = |n: &str| n == "C1_t00.mkv";
    assert_eq!(staged_name("C1_t00.mkv", taken), "C1_d2_t00.mkv");

    let taken_twice = |n: &str| n == "C1_t00.mkv" || n == "C1_d2_t00.mkv";
    assert_eq!(staged_name("C1_t00.mkv", taken_twice), "C1_d3_t00.mkv");
}

#[test]
fn a_free_name_is_kept_and_a_name_without_a_title_suffix_gets_the_counter_at_the_end() {
    assert_eq!(staged_name("C1_t00.mkv", |_| false), "C1_t00.mkv");
    assert_eq!(
        staged_name("Movie.mkv", |n| n == "Movie.mkv"),
        "Movie_d2.mkv"
    );
}

#[test]
fn the_title_index_is_read_through_the_counter() {
    assert_eq!(title_index("C1_d2_t03.mkv"), Some(3));
    assert_eq!(title_index("C1_t00.mkv"), Some(0));
    assert_eq!(title_index("E05.mkv"), None);
}

#[test]
fn episodes_are_numbered_in_name_order_from_the_index() {
    let plan = plan_episode_renames(&names(&["C1_t02.mkv", "C1_t01.mkv"]), 5, |_| false);
    assert_eq!(
        plan,
        EpisodeRenames {
            done: vec![
                ("C1_t01.mkv".to_string(), "E05.mkv".to_string()),
                ("C1_t02.mkv".to_string(), "E06.mkv".to_string()),
            ],
            blocked: None,
        }
    );
}

#[test]
fn episodes_follow_title_order_not_the_disc_counter() {
    // Disc 2 collided on t01 and got a counter; its t00 and t02 did not.
    let names = names(&["C1_d2_t01.mkv", "C1_t00.mkv", "C1_t02.mkv"]);
    let plan = plan_episode_renames(&names, 5, |_| false);
    assert_eq!(
        plan.done,
        vec![
            ("C1_t00.mkv".to_string(), "E05.mkv".to_string()),
            ("C1_d2_t01.mkv".to_string(), "E06.mkv".to_string()),
            ("C1_t02.mkv".to_string(), "E07.mkv".to_string()),
        ]
    );
}

#[test]
fn a_folder_name_that_is_empty_or_a_dot_falls_back_to_the_label() {
    assert_eq!(folder_name(Some("?"), Some("G7_1"), "s"), "G7_1");
    assert_eq!(folder_name(Some(".."), None, "s"), "Movie_s");
    assert_eq!(folder_name(Some("."), Some("G7_1"), "s"), "G7_1");
}

#[test]
fn a_file_already_named_as_an_episode_is_left_alone() {
    let plan = plan_episode_renames(&names(&["E01.mkv", "C1_t00.mkv"]), 2, |_| false);
    assert_eq!(
        plan.done,
        vec![("C1_t00.mkv".to_string(), "E02.mkv".to_string())]
    );
}

#[test]
fn renaming_stops_at_a_taken_target_rather_than_scattering() {
    let plan = plan_episode_renames(
        &names(&["C1_t00.mkv", "C1_t01.mkv", "C1_t02.mkv"]),
        1,
        |n| n == "E02.mkv",
    );
    assert_eq!(
        plan.done,
        vec![("C1_t00.mkv".to_string(), "E01.mkv".to_string())]
    );
    assert_eq!(plan.blocked.as_deref(), Some("E02.mkv"));
}

#[test]
fn the_opening_mode_names_makemkvs_default_when_it_is_not_set() {
    assert_eq!(opening_mode(None), "MakeMKV default (no settings.conf)");
    assert_eq!(
        opening_mode(Some("app_Language = \"en\"\n")),
        "MakeMKV default (settings.conf says nothing about DVDs)"
    );
    assert_eq!(
        opening_mode(Some("  dvd_opening = CellFull\n")),
        "dvd_opening = CellFull"
    );
}

#[test]
fn the_title_table_has_a_header_and_one_line_per_title() {
    let table = title_table(&parse_titles(&recorded_info(), 3600));
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines.len(), 5, "header plus four titles: {table}");
    assert!(lines[0].starts_with("Title"));
    assert!(lines[1].starts_with("t00"));
    assert!(lines[1].contains("2:40:35"));
}

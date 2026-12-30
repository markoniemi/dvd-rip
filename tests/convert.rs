//! The pure decisions of `dvdrip convert`: which file a pass picks up, which subtitle
//! tracks get OCR'd, what argv each tool gets, and how the OCR'd SRTs are named.
//! Nothing here runs HandBrake, seconv or mkvmerge; the encode is a human's check.

use dvdrip::cmd_convert::{
    folder_selected, handbrake_args, is_pending, ocr_verdict, plan_ocr, remux_args, seconv_args,
    track_names, OcrVerdict, Srt, TrackStatus,
};
use dvdrip::mkv::SubtitleTrack;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn argv(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

fn track(id: u64, language: Option<&str>) -> SubtitleTrack {
    SubtitleTrack {
        id,
        language: language.map(str::to_string),
    }
}

fn srt(track: u64, lang: &str, cues: usize) -> Srt {
    Srt {
        path: PathBuf::from(format!("t{track}.srt")),
        lang: lang.to_string(),
        track,
        cues,
    }
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn pick_up_skips_a_marked_file_and_one_still_being_written() {
    let stable = Duration::from_secs(30);

    assert!(
        !is_pending(true, Duration::from_secs(600), stable),
        "marker exists"
    );
    assert!(
        !is_pending(false, Duration::from_secs(5), stable),
        "still being written"
    );
    assert!(is_pending(false, Duration::from_secs(600), stable));
    assert!(
        is_pending(false, stable, stable),
        "exactly StableSeconds old is settled"
    );
}

#[test]
fn only_picks_exactly_that_folder() {
    assert!(folder_selected("Kiki", Some("Kiki")));
    assert!(
        !folder_selected("Kiki_2", Some("Kiki")),
        "no prefix matching"
    );
    assert!(folder_selected("Anything", None));
}

#[test]
fn ocr_keeps_wanted_languages_and_maps_und_or_missing_to_the_default() {
    let tracks = [
        track(1, Some("eng")),
        track(2, Some("fin")),
        track(3, Some("und")),
        track(4, None),
        track(5, Some("jpn")),
    ];
    let planned = plan_ocr(
        &tracks,
        &strings(&["fin", "eng"]),
        "fin",
        &strings(&["fin", "eng"]),
    );

    let got: Vec<(u64, &str, TrackStatus)> = planned
        .iter()
        .map(|p| (p.id, p.lang.as_str(), p.status))
        .collect();
    assert_eq!(
        got,
        vec![
            (1, "eng", TrackStatus::Ocr),
            (2, "fin", TrackStatus::Ocr),
            (3, "fin", TrackStatus::Ocr),
            (4, "fin", TrackStatus::Ocr),
        ],
        "jpn is not in SubtitleLanguages, so it is dropped"
    );
}

#[test]
fn missing_traineddata_is_a_reported_failure_not_a_silent_skip() {
    let tracks = [track(1, Some("eng")), track(2, Some("fin"))];
    let planned = plan_ocr(
        &tracks,
        &strings(&["fin", "eng"]),
        "fin",
        &strings(&["fin"]),
    );

    let eng = planned
        .iter()
        .find(|p| p.lang == "eng")
        .expect("eng track is planned");
    assert_eq!(eng.status, TrackStatus::NoTrainedData);
    let fin = planned
        .iter()
        .find(|p| p.lang == "fin")
        .expect("fin track is planned");
    assert_eq!(fin.status, TrackStatus::Ocr);
}

#[test]
fn seconv_track_number_is_the_mkvmerge_id_plus_one() {
    let args = seconv_args(Path::new("raw.mkv"), 1, "fin", Path::new("out"));

    assert!(
        args.contains(&OsString::from("--track-number:2")),
        "args were {args:?}"
    );
    assert!(args.contains(&OsString::from("--ocr-language:fin")));
    assert!(args.contains(&OsString::from("--overwrite")));
}

#[test]
fn sparse_srt_is_kept_not_reported_as_failure() {
    // A forced-caption track OCRs to two cues. seconv exits 0 and writes the SRT.
    assert_eq!(ocr_verdict(0, true), OcrVerdict::Ok);

    let names = track_names(&[srt(2, "eng", 2)]);
    assert_eq!(
        names[0].name, "eng (OCR)",
        "alone, it is the full track, not forced"
    );
    assert!(!names[0].forced);
}

#[test]
fn seconv_failures_are_told_apart_from_a_missing_srt() {
    assert_eq!(ocr_verdict(1, true), OcrVerdict::Failed);
    assert_eq!(ocr_verdict(1, false), OcrVerdict::Failed);
    assert_eq!(
        ocr_verdict(0, false),
        OcrVerdict::NoSrt,
        "exit 0 with nothing written"
    );
}

#[test]
fn two_same_language_srts_name_the_smaller_one_forced() {
    let names = track_names(&[srt(2, "fin", 400), srt(3, "fin", 2)]);

    assert_eq!(
        names[0].name, "fin (OCR)",
        "the full track keeps the plain name"
    );
    assert!(!names[0].forced);
    assert_eq!(names[1].name, "fin (OCR, forced)");
    assert!(names[1].forced, "forced flags come with the name");
}

#[test]
fn a_middling_same_language_track_keeps_its_track_number_in_the_name() {
    // 100 cues against 400 is above the 20 % cut-off, so it is not forced.
    let names = track_names(&[srt(2, "fin", 400), srt(7, "fin", 100)]);

    assert_eq!(names[1].name, "fin (OCR, track 7)");
    assert!(!names[1].forced);
}

#[test]
fn remux_argv_names_the_forced_track_and_drops_bitmaps_only_on_request() {
    let srts = [srt(2, "fin", 400), srt(3, "fin", 2)];
    let target = Path::new("out.mkv");
    let tmp = Path::new("out.mkv.withsubs.tmp.mkv");

    let kept = remux_args(target, tmp, false, &srts);
    assert!(!kept.contains(&OsString::from("--no-subtitles")));
    assert!(kept.contains(&OsString::from("0:fin (OCR, forced)")));
    assert!(kept.contains(&OsString::from("--forced-display-flag")));

    let replaced = remux_args(target, tmp, true, &srts);
    assert!(replaced.contains(&OsString::from("--no-subtitles")));
}

#[test]
fn handbrake_argv_matches_convertnext_character_for_character() {
    let got = handbrake_args(
        Path::new("in.mkv"),
        Path::new("out.mkv"),
        &strings(&["fin", "eng", "jpn"]),
        &strings(&["fin", "eng"]),
    );

    assert_eq!(
        got,
        argv(&[
            "-i",
            "in.mkv",
            "-o",
            "out.mkv",
            "--verbose=0",
            "-e",
            "x265",
            "-q",
            "22",
            "--audio-lang-list",
            "fin,eng,jpn",
            "--all-audio",
            "--aencoder",
            "copy",
            "--subtitle-lang-list",
            "fin,eng",
            "--all-subtitles",
        ])
    );
}

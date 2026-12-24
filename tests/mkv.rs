use dvdrip::mkv::{
    parse_chapter_starts, parse_duration_seconds, parse_subtitle_tracks, SubtitleTrack,
};

// Recorded from I:\Video\Ghibli\KikisDeliveryService.mkv (a 12-chapter film).
const KIKI_JSON: &str = include_str!("fixtures/kiki-mkvmerge.json");
const KIKI_CHAPTERS: &str = include_str!("fixtures/kiki-chapters.txt");

#[test]
fn duration_parses_from_nanoseconds_to_seconds() {
    let seconds = parse_duration_seconds(KIKI_JSON).unwrap();
    assert!((seconds - 5928.0).abs() < 1e-6, "got {seconds}");
}

#[test]
fn twelve_chapter_lines_give_twelve_ascending_starts() {
    let starts = parse_chapter_starts(KIKI_CHAPTERS);
    assert_eq!(starts.len(), 12);
    assert_eq!(starts[0], 0.0);
    assert!(
        starts.windows(2).all(|pair| pair[0] < pair[1]),
        "not ascending: {starts:?}"
    );
}

#[test]
fn malformed_chapter_line_is_skipped_not_fatal() {
    let dump = format!("{KIKI_CHAPTERS}CHAPTER99=not-a-time\n");
    assert_eq!(parse_chapter_starts(&dump).len(), 12);
}

#[test]
fn recorded_subtitle_tracks_are_read() {
    let tracks = parse_subtitle_tracks(KIKI_JSON).unwrap();
    assert_eq!(
        tracks,
        vec![
            SubtitleTrack {
                id: 3,
                language: Some("fin".into())
            },
            SubtitleTrack {
                id: 4,
                language: Some("fin".into())
            },
        ]
    );
}

#[test]
fn no_subtitle_track_gives_empty_list_not_error() {
    let json = r#"{"container":{"properties":{"duration":1000000000}},
        "tracks":[{"id":0,"type":"video","properties":{}},{"id":1,"type":"audio","properties":{"language":"eng"}}]}"#;
    assert_eq!(parse_subtitle_tracks(json).unwrap(), vec![]);
}

#[test]
fn subtitle_track_without_language_is_none() {
    let json = r#"{"container":{"properties":{"duration":1000000000}},
        "tracks":[{"id":5,"type":"subtitles","properties":{}}]}"#;
    assert_eq!(
        parse_subtitle_tracks(json).unwrap(),
        vec![SubtitleTrack {
            id: 5,
            language: None
        }]
    );
}

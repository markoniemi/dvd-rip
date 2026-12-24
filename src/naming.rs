//! File and folder naming rules: which folder is a season, which file name is an
//! episode tag, and what a converted file is called.
//!
//! The patterns match `Scripts/Config.ps1` and `Scripts/ConvertNext.ps1`. PowerShell's
//! `-match` is case-insensitive, so these are too.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesInfo {
    pub show: String,
    pub season: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EpisodeTag {
    pub first: u32,
    pub last: u32,
    /// Canonical form: `E05`, or `E01-E03` for a range.
    pub tag: String,
}

static SEASON_FOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?P<show>.+?)[_ ]?S(?P<season>\d{1,2})$").unwrap());

static EPISODE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^E(?P<first>\d{1,3})(-E?(?P<last>\d{1,3}))?$").unwrap());

/// `The_Crown_S01` and `TheCrownS01` are season 1 of a show. Underscores in the
/// show name become spaces; nothing else is changed.
pub fn series_info(dir_name: &str) -> Option<SeriesInfo> {
    let caps = SEASON_FOLDER.captures(dir_name)?;
    Some(SeriesInfo {
        show: caps["show"].replace('_', " "),
        season: caps["season"].parse().ok()?,
    })
}

/// `E05` is one episode; `E01-E03` and `E01-03` are a range. A range that runs
/// backwards is not a tag.
pub fn episode_tag(base_name: &str) -> Option<EpisodeTag> {
    let caps = EPISODE_TAG.captures(base_name)?;
    let first: u32 = caps["first"].parse().ok()?;
    let last: u32 = match caps.name("last") {
        Some(m) => m.as_str().parse().ok()?,
        None => first,
    };
    if last < first {
        return None;
    }
    let tag = if last == first {
        format!("E{first:02}")
    } else {
        format!("E{first:02}-E{last:02}")
    };
    Some(EpisodeTag { first, last, tag })
}

/// The converted file's name, without a folder.
///
/// * In a season folder with an episode tag: `<Show> - S01E05.mkv`, or
///   `<Show> - S01E01-E03.mkv` for a range.
/// * Otherwise, with siblings in the folder: `<folder> - <base>.mkv`.
/// * Otherwise: `<folder>.mkv`.
pub fn output_name(dir: &str, raw_base: &str, multiple: bool) -> String {
    if let (Some(series), Some(tag)) = (series_info(dir), episode_tag(raw_base)) {
        return format!("{} - S{:02}{}.mkv", series.show, series.season, tag.tag);
    }
    if multiple {
        return format!("{dir} - {raw_base}.mkv");
    }
    format!("{dir}.mkv")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn season_folder_with_underscores_and_without() {
        assert_eq!(
            series_info("The_Crown_S01"),
            Some(SeriesInfo {
                show: "The Crown".into(),
                season: 1
            })
        );
        assert_eq!(
            series_info("TheCrownS01"),
            Some(SeriesInfo {
                show: "TheCrown".into(),
                season: 1
            })
        );
    }

    #[test]
    fn plain_folder_is_not_a_season() {
        assert_eq!(series_info("KikisDeliveryService"), None);
        assert_eq!(series_info("Ghibli"), None);
    }

    #[test]
    fn single_episode_tag() {
        let tag = episode_tag("E05").unwrap();
        assert_eq!((tag.first, tag.last, tag.tag.as_str()), (5, 5, "E05"));
    }

    #[test]
    fn range_tags_canonicalise() {
        assert_eq!(episode_tag("E01-E03").unwrap().tag, "E01-E03");
        assert_eq!(episode_tag("E01-03").unwrap().tag, "E01-E03");
    }

    #[test]
    fn backwards_range_is_not_a_tag() {
        assert_eq!(episode_tag("E03-E01"), None);
    }

    #[test]
    fn season_folder_gives_show_season_episode() {
        assert_eq!(
            output_name("The_Crown_S01", "E05", false),
            "The Crown - S01E05.mkv"
        );
        assert_eq!(
            output_name("The_Crown_S01", "E01-E03", true),
            "The Crown - S01E01-E03.mkv"
        );
    }

    #[test]
    fn movie_folder_with_siblings_uses_folder_and_base() {
        assert_eq!(output_name("Ghibli", "E05", true), "Ghibli - E05.mkv");
    }

    #[test]
    fn lone_file_takes_the_folder_name() {
        assert_eq!(
            output_name("KikisDeliveryService", "Main", false),
            "KikisDeliveryService.mkv"
        );
    }
}

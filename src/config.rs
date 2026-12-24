//! `config.toml`: every key in docs/Configuration.md, under the same name.
//!
//! A missing file means all defaults. A partial file overrides only the keys it
//! names. Unknown keys are ignored, so one file can serve several commands.

use anyhow::{Context, Result};
use serde::{Deserialize, Deserializer};
use std::path::{Path, PathBuf};

pub const CONFIG_FILE: &str = "config.toml";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(rename = "VideoRoot")]
    pub video_root: PathBuf,
    #[serde(rename = "DriveLetter")]
    pub drive_letter: String,
    #[serde(rename = "MinLengthSeconds")]
    pub min_length_seconds: u32,
    /// Tool paths are `None` unless the file sets them. An unset path falls
    /// through to PATH and then to the default install path; see `tools`.
    #[serde(rename = "MakeMKV_Exe")]
    pub makemkv_exe: Option<PathBuf>,
    #[serde(rename = "HandBrake_Exe")]
    pub handbrake_exe: Option<PathBuf>,
    #[serde(rename = "Seconv_Exe")]
    pub seconv_exe: Option<PathBuf>,
    #[serde(rename = "MkvMerge_Exe")]
    pub mkvmerge_exe: Option<PathBuf>,
    #[serde(rename = "MkvExtract_Exe")]
    pub mkvextract_exe: Option<PathBuf>,
    #[serde(rename = "TesseractDir")]
    pub tesseract_dir: Option<PathBuf>,
    #[serde(rename = "StableSeconds")]
    pub stable_seconds: u32,
    #[serde(rename = "DefaultOcrLanguage")]
    pub default_ocr_language: String,
    #[serde(rename = "AudioLanguages", deserialize_with = "language_list")]
    pub audio_languages: Vec<String>,
    #[serde(rename = "SubtitleLanguages", deserialize_with = "language_list")]
    pub subtitle_languages: Vec<String>,
    #[serde(rename = "MinEpisodeSeconds")]
    pub min_episode_seconds: u32,
    #[serde(rename = "MaxEpisodeSeconds")]
    pub max_episode_seconds: u32,
    #[serde(rename = "MultiEpisodeRatio")]
    pub multi_episode_ratio: f64,
    #[serde(rename = "DurationToleranceSeconds")]
    pub duration_tolerance_seconds: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            video_root: PathBuf::from(r"I:\Video"),
            drive_letter: "J:".to_string(),
            min_length_seconds: 3600,
            makemkv_exe: None,
            handbrake_exe: None,
            seconv_exe: None,
            mkvmerge_exe: None,
            mkvextract_exe: None,
            tesseract_dir: None,
            stable_seconds: 30,
            default_ocr_language: "fin".to_string(),
            audio_languages: split_languages("fin,eng,jpn"),
            subtitle_languages: split_languages("fin,eng"),
            min_episode_seconds: 900,
            max_episode_seconds: 6000,
            multi_episode_ratio: 1.8,
            duration_tolerance_seconds: 3,
        }
    }
}

impl Config {
    /// Parse a TOML document. Keys it does not name keep their defaults.
    pub fn from_toml_str(text: &str) -> Result<Config> {
        toml::from_str(text).context("config.toml is not valid TOML or has a wrong value type")
    }

    /// Load `dir/config.toml`, or the defaults when that file does not exist.
    pub fn load(dir: &Path) -> Result<Config> {
        let path = dir.join(CONFIG_FILE);
        if !path.exists() {
            return Ok(Config::default());
        }
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        Config::from_toml_str(&text).with_context(|| format!("in {}", path.display()))
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LanguageList {
    Comma(String),
    Array(Vec<String>),
}

/// Accepts `["fin", "eng"]` or the older `"fin,eng"` string.
fn language_list<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    Ok(match LanguageList::deserialize(d)? {
        LanguageList::Comma(s) => split_languages(&s),
        LanguageList::Array(v) => v,
    })
}

fn split_languages(s: &str) -> Vec<String> {
    s.split(',')
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

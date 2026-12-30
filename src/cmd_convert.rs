//! `dvdrip convert`: encode pending raw rips to H.265 and OCR their subtitles.
//! Ported from `Scripts/ConvertNext.ps1`. The decisions are pure functions at the
//! top and are unit-tested; the orchestration below them runs the tools.
//!
//! Raw files are never touched or deleted. Each one gets a `.converted` marker when
//! it is done, and a `.log` beside it that keeps every tool's output.

use crate::config::Config;
use crate::mkv::{self, SubtitleTrack};
use crate::naming;
use crate::proc::{run_logged, LogFile, Progress};
use crate::tools::Tools;
use anyhow::{bail, Context, Result};
use std::cmp::Reverse;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The options `convert` takes on the command line.
#[derive(Debug, clap::Args)]
pub struct Options {
    /// Keep polling for new raw folders instead of exiting when the queue drains.
    #[arg(long)]
    pub watch: bool,
    /// How long --watch waits between looks.
    #[arg(long, default_value_t = 60)]
    pub poll_seconds: u64,
    /// H.265 encode only, no OCR pass.
    #[arg(long)]
    pub skip_subtitles: bool,
    /// Drop the original bitmap subtitle tracks, keeping only the OCR'd SRT.
    #[arg(long)]
    pub replace_bitmap_subs: bool,
    /// Restrict this run to one raw subfolder, by name.
    #[arg(long)]
    pub only: Option<String>,
}

fn os(value: impl AsRef<OsStr>) -> OsString {
    value.as_ref().to_os_string()
}

// ------------------------------------------------------------------ decisions

/// A raw file is picked up when it has no marker and has not changed for `stable`.
/// A file written more recently may still be a rip in progress.
pub fn is_pending(marker_exists: bool, age: Duration, stable: Duration) -> bool {
    !marker_exists && age >= stable
}

/// `--only` names one raw subfolder, matched exactly.
pub fn folder_selected(name: &str, only: Option<&str>) -> bool {
    only.is_none_or(|wanted| wanted == name)
}

/// The argv for HandBrake, verbatim from ConvertNext.ps1. No crop option: that is
/// `auto-crop-differs-per-file`'s to fix.
pub fn handbrake_args(raw: &Path, out: &Path, audio: &[String], subs: &[String]) -> Vec<OsString> {
    vec![
        os("-i"),
        os(raw),
        os("-o"),
        os(out),
        os("--verbose=0"),
        os("-e"),
        os("x265"),
        os("-q"),
        os("22"),
        os("--audio-lang-list"),
        os(audio.join(",")),
        os("--all-audio"),
        os("--aencoder"),
        os("copy"),
        os("--subtitle-lang-list"),
        os(subs.join(",")),
        os("--all-subtitles"),
    ]
}

/// Whether a subtitle track is worth OCR'ing, and whether Tesseract has data for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackStatus {
    Ocr,
    /// No `<lang>.traineddata` in Tesseract: seconv cannot address the track.
    NoTrainedData,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedTrack {
    /// The mkvmerge track id.
    pub id: u64,
    pub lang: String,
    pub status: TrackStatus,
}

/// Keeps only the tracks in `wanted` (`SubtitleLanguages`). A track with no language
/// or `und` takes `default_lang`. `have_data` lists the Tesseract languages installed.
pub fn plan_ocr(
    tracks: &[SubtitleTrack],
    wanted: &[String],
    default_lang: &str,
    have_data: &[String],
) -> Vec<PlannedTrack> {
    let wanted: Vec<String> = wanted
        .iter()
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    tracks
        .iter()
        .filter_map(|track| {
            let lang = track
                .language
                .as_deref()
                .filter(|l| *l != "und")
                .unwrap_or(default_lang);
            if !wanted.contains(&lang.to_lowercase()) {
                return None;
            }
            let status = if have_data.iter().any(|d| d.eq_ignore_ascii_case(lang)) {
                TrackStatus::Ocr
            } else {
                TrackStatus::NoTrainedData
            };
            Some(PlannedTrack {
                id: track.id,
                lang: lang.to_string(),
                status,
            })
        })
        .collect()
}

/// seconv's argv for one track. `--track-number` is mkvmerge's id + 1: the Matroska
/// track number.
pub fn seconv_args(raw: &Path, track_id: u64, lang: &str, out_dir: &Path) -> Vec<OsString> {
    let mut output = OsString::from("--output-folder:");
    output.push(out_dir.as_os_str());
    vec![
        os(raw),
        os("subrip"),
        os(format!("--track-number:{}", track_id + 1)),
        os("--ocr-engine:tesseract"),
        os(format!("--ocr-language:{lang}")),
        output,
        os("--overwrite"),
    ]
}

/// What one OCR pass produced. The exit code is not the whole verdict: seconv can
/// report that it found the subtitle image, fail to read it, and still exit 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrVerdict {
    Ok,
    Failed,
    /// Exit 0, but no SRT was written.
    NoSrt,
}

pub fn ocr_verdict(exit_code: i32, srt_produced: bool) -> OcrVerdict {
    if exit_code != 0 {
        OcrVerdict::Failed
    } else if !srt_produced {
        OcrVerdict::NoSrt
    } else {
        OcrVerdict::Ok
    }
}

/// One OCR'd SRT, ready to remux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Srt {
    pub path: PathBuf,
    pub lang: String,
    /// The Matroska track number (mkvmerge id + 1).
    pub track: u64,
    /// The number of `-->` lines in the SRT.
    pub cues: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackName {
    pub name: String,
    /// A forced or partial track: kept, but not the default.
    pub forced: bool,
}

/// Names for each SRT. With several in one language, the one with the most cues is the
/// full subtitle (the first of them on a tie). A track under a fifth of its cues is a
/// forced/partial track; a middling one keeps its track number in the name.
pub fn track_names(srts: &[Srt]) -> Vec<TrackName> {
    srts.iter().map(|srt| name_one(srt, srts)).collect()
}

fn name_one(srt: &Srt, all: &[Srt]) -> TrackName {
    let primary = all
        .iter()
        .filter(|other| other.lang == srt.lang)
        .min_by_key(|other| Reverse(other.cues))
        .unwrap_or(srt);
    if srt.track == primary.track {
        named(&srt.lang, "", false)
    } else if (srt.cues as f64) < (primary.cues as f64 * 0.2).max(1.0) {
        named(&srt.lang, ", forced", true)
    } else {
        named(&srt.lang, &format!(", track {}", srt.track), false)
    }
}

fn named(lang: &str, detail: &str, forced: bool) -> TrackName {
    TrackName {
        name: format!("{lang} (OCR{detail})"),
        forced,
    }
}

/// mkvmerge's argv for the remux. The output is written to `tmp` and moved over
/// `target` afterwards. `replace_bitmap` drops the bitmap subtitle tracks.
pub fn remux_args(target: &Path, tmp: &Path, replace_bitmap: bool, srts: &[Srt]) -> Vec<OsString> {
    let mut args = vec![os("-o"), os(tmp)];
    if replace_bitmap {
        args.push(os("--no-subtitles"));
    }
    args.push(os(target));
    for (srt, name) in srts.iter().zip(track_names(srts)) {
        args.extend([
            os("--language"),
            os(format!("0:{}", srt.lang)),
            os("--track-name"),
            os(format!("0:{}", name.name)),
        ]);
        if name.forced {
            args.extend([
                os("--forced-display-flag"),
                os("0:yes"),
                os("--default-track-flag"),
                os("0:no"),
            ]);
        }
        args.push(os(&srt.path));
    }
    args
}

/// The `.converted` marker beside a raw file.
pub fn marker_path(raw: &Path) -> PathBuf {
    with_suffix(raw, ".converted")
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

// -------------------------------------------------------------- orchestration

/// The tool a pass cannot run without, or an error that names the config key to set.
fn required(tools: &Tools, name: &str, key: &str) -> Result<PathBuf> {
    match tools.get(name) {
        Some(path) => Ok(path.to_path_buf()),
        None => bail!("{name} not found: set {key} in config.toml, or put it on PATH"),
    }
}

/// Puts Tesseract on PATH for seconv, which shells out to it.
fn put_tesseract_on_path(dir: &Path) {
    let current = std::env::var_os("PATH").unwrap_or_default();
    let mut paths: Vec<PathBuf> = std::env::split_paths(&current).collect();
    if !paths.iter().any(|p| p == dir) {
        paths.push(dir.to_path_buf());
        if let Ok(joined) = std::env::join_paths(paths) {
            std::env::set_var("PATH", joined);
        }
    }
}

/// Each `*.traineddata` in `tessdata`, as a language code. Read once per run.
fn languages_with_data(tessdata: Option<&Path>) -> Vec<String> {
    let Some(dir) = tessdata else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".traineddata").map(str::to_string)
        })
        .collect()
}

struct Pass<'a> {
    cfg: &'a Config,
    tools: &'a Tools,
    handbrake: PathBuf,
    seconv: PathBuf,
    mkvmerge: PathBuf,
    have_data: Vec<String>,
    opts: &'a Options,
}

impl Pass<'_> {
    /// Scans the raw folders once and converts what is pending. Returns whether any
    /// file was looked at for work.
    fn run(&self, lost: &mut u32) -> Result<bool> {
        let mut did_work = false;
        for dir in sorted_dirs(&self.cfg.video_root)? {
            let dir_name = file_name_of(&dir);
            if !folder_selected(&dir_name, self.opts.only.as_deref()) {
                continue;
            }
            let raws = sorted_mkvs(&dir)?;
            let multiple = raws.len() > 1;
            for raw in &raws {
                did_work |= self.convert_one(&dir_name, raw, multiple, lost)?;
            }
        }
        Ok(did_work)
    }

    /// Returns whether this file was worked on.
    fn convert_one(
        &self,
        dir_name: &str,
        raw: &Path,
        multiple: bool,
        lost: &mut u32,
    ) -> Result<bool> {
        let marker = marker_path(raw);
        let marker_exists = marker.exists();
        let stable = Duration::from_secs(u64::from(self.cfg.stable_seconds));
        if !is_pending(marker_exists, file_age(raw), stable) {
            if !marker_exists {
                println!(" Skipping (still being written): {}", raw.display());
            }
            return Ok(false);
        }

        let raw_stem = raw
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let out = self
            .cfg
            .video_root
            .join(naming::output_name(dir_name, &raw_stem, multiple));
        println!();
        println!(
            " {dir_name}\\{} -> {}",
            file_name_of(raw),
            file_name_of(&out)
        );

        if out.exists() {
            println!(
                " Output already exists, skipping encode and marking done: {}",
                out.display()
            );
            mark_done(&marker)?;
            return Ok(true);
        }

        let mut log = LogFile::append(&with_suffix(raw, ".log"))?;
        log.line(&format!("##### ConvertNext {}", raw.display()));
        let args = handbrake_args(
            raw,
            &out,
            &self.cfg.audio_languages,
            &self.cfg.subtitle_languages,
        );
        let code = run_logged(
            &self.handbrake,
            &args,
            &mut log,
            "encode",
            Progress::Percent,
        )?;

        if code == 0 && out.exists() {
            println!("   encode   done, {}", out.display());
            if !self.opts.skip_subtitles {
                *lost += self.ocr_or_count_lost(raw, &out, &mut log);
            }
            mark_done(&marker)?;
            println!("   done     {}", out.display());
        } else {
            println!("   encode   HandBrake failed (exit {code}) - will retry next run");
            let _ = fs::remove_file(&out);
        }
        Ok(true)
    }

    /// An error in the OCR step is reported and counted as lost, never propagated. The
    /// encode is already on disk: stopping here would leave the output without a marker,
    /// and the next run would mark it done with no subtitles at all.
    fn ocr_or_count_lost(&self, raw: &Path, target: &Path, log: &mut LogFile) -> u32 {
        match self.add_ocr(raw, target, log) {
            Ok(lost) => lost,
            Err(e) => {
                println!("   subs     OCR step failed: {e:#} - subtitles not added");
                log.line(&format!("OCR step failed: {e:#}"));
                1
            }
        }
    }

    /// OCRs every wanted subtitle track of `raw`, then remuxes the SRTs into `target`.
    /// Returns the number of tracks that were supposed to be OCR'd and are not in the
    /// output. Best effort: a failed OCR pass does not undo the encode.
    fn add_ocr(&self, raw: &Path, target: &Path, log: &mut LogFile) -> Result<u32> {
        let tracks = mkv::subtitle_tracks(raw, self.tools)?;
        let planned = plan_ocr(
            &tracks,
            &self.cfg.subtitle_languages,
            &self.cfg.default_ocr_language,
            &self.have_data,
        );
        if planned.is_empty() {
            println!("   subs     no wanted subtitle track in the raw file - nothing to OCR");
            return Ok(0);
        }

        let work = std::env::temp_dir().join(format!(
            "dvdrip_ocr_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&work)?;
        let result = self.ocr_and_remux(raw, target, &planned, &work, log);
        let _ = fs::remove_dir_all(&work);
        result
    }

    fn ocr_and_remux(
        &self,
        raw: &Path,
        target: &Path,
        planned: &[PlannedTrack],
        work: &Path,
        log: &mut LogFile,
    ) -> Result<u32> {
        let mut failed = 0;
        let mut srts = Vec::new();
        for track in planned {
            if track.status == TrackStatus::NoTrainedData {
                log.line(&format!(
                    "skipped track #{} ({}): no traineddata",
                    track.id + 1,
                    track.lang
                ));
                failed += report_lost(track, &format!("no {}.traineddata", track.lang));
                continue;
            }
            let track_dir = work.join(format!("t{}", track.id + 1));
            fs::create_dir_all(&track_dir)?;
            let label = format!("seconv OCR track #{} ({})", track.id + 1, track.lang);
            let args = seconv_args(raw, track.id, &track.lang, &track_dir);
            let code = run_logged(&self.seconv, &args, log, &label, Progress::Off)?;
            let srt = if code == 0 {
                first_srt(&track_dir)?
            } else {
                None
            };
            match ocr_verdict(code, srt.is_some()) {
                OcrVerdict::Ok => srts.push(kept_srt(track, srt.expect("Ok verdict has an SRT"))?),
                OcrVerdict::Failed => {
                    failed += report_lost(track, &format!("seconv failed (exit {code})"))
                }
                OcrVerdict::NoSrt => failed += report_lost(track, "seconv wrote no SRT"),
            }
        }

        if srts.is_empty() {
            println!("   subs     no SRT came out of seconv - bitmap subs kept as they are");
            return Ok(failed);
        }

        let tmp = with_suffix(target, ".withsubs.tmp.mkv");
        let args = remux_args(target, &tmp, self.opts.replace_bitmap_subs, &srts);
        let code = run_logged(
            &self.mkvmerge,
            &args,
            log,
            "mkvmerge (remux OCR subtitles)",
            Progress::Off,
        )?;

        // mkvmerge: 0 = ok, 1 = ok with warnings, 2 = failure.
        if code <= 1 && tmp.exists() {
            fs::rename(&tmp, target)?;
            println!(
                "   subs     {} of {} tracks OCR'd and remuxed",
                srts.len(),
                planned.len()
            );
        } else {
            println!(
                "   subs     mkvmerge remux failed (exit {code}) - bitmap subs kept as they are"
            );
            let _ = fs::remove_file(&tmp);
            failed += srts.len() as u32;
        }
        Ok(failed)
    }
}

/// Prints a track that did not make it into the output. Returns 1, for the caller's count.
fn report_lost(track: &PlannedTrack, why: &str) -> u32 {
    println!(
        "   subs     track #{} ({}): {why} - lost",
        track.id + 1,
        track.lang
    );
    1
}

fn kept_srt(track: &PlannedTrack, path: PathBuf) -> Result<Srt> {
    let cues = count_cues(&path)?;
    Ok(Srt {
        path,
        lang: track.lang.clone(),
        track: track.id + 1,
        cues,
    })
}

fn mark_done(marker: &Path) -> Result<()> {
    fs::write(marker, b"")?;
    Ok(())
}

/// The entries of `dir` that `keep` accepts, sorted by path.
fn sorted_entries(dir: &Path, keep: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| keep(p))
        .collect();
    paths.sort();
    Ok(paths)
}

fn sorted_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    sorted_entries(root, |p| p.is_dir())
}

fn sorted_mkvs(dir: &Path) -> Result<Vec<PathBuf>> {
    sorted_entries(dir, |p| {
        p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("mkv"))
            && p.is_file()
    })
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn file_age(path: &Path) -> Duration {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .unwrap_or(Duration::ZERO)
}

fn first_srt(dir: &Path) -> Result<Option<PathBuf>> {
    Ok(fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("srt")))
        .min())
}

fn count_cues(srt: &Path) -> Result<usize> {
    let text = String::from_utf8_lossy(&fs::read(srt)?).into_owned();
    Ok(text.lines().filter(|l| l.contains("-->")).count())
}

/// Runs the convert command. Returns the exit code: 1 when an OCR'd track is missing
/// from the output, otherwise 0.
pub fn run(cfg: &Config, tools: &Tools, opts: &Options) -> Result<ExitCode> {
    let handbrake = required(tools, "HandBrakeCLI", "HandBrake_Exe")?;
    let seconv = required(tools, "seconv", "Seconv_Exe")?;
    let mkvmerge = required(tools, "mkvmerge", "MkvMerge_Exe")?;
    let tesseract_dir = cfg.tesseract_dir.clone().or_else(|| {
        tools
            .get("tesseract")
            .and_then(|t| t.parent().map(Path::to_path_buf))
    });
    if let Some(dir) = &tesseract_dir {
        put_tesseract_on_path(dir);
    }
    let tessdata = tesseract_dir.as_ref().map(|d| d.join("tessdata"));
    let pass = Pass {
        cfg,
        tools,
        handbrake,
        seconv,
        mkvmerge,
        have_data: languages_with_data(tessdata.as_deref()),
        opts,
    };

    let mut lost = 0u32;
    loop {
        if !pass.run(&mut lost)? {
            println!("No pending raw files to convert.");
        }
        if !opts.watch {
            break;
        }
        println!(
            "Waiting {} s for new raw folders... (Ctrl+C to stop)",
            opts.poll_seconds
        );
        thread::sleep(Duration::from_secs(opts.poll_seconds));
    }

    if lost > 0 {
        println!();
        println!(" {lost} subtitle track(s) were supposed to be OCR'd and are not in the output.");
        println!(" The .log beside each raw file says which track, and what seconv did.");
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

//! `dvdrip rip`: one disc into a raw folder under `VideoRoot`, with MakeMKV. Ported
//! from `Scripts/RipDisc.ps1`. The parse and the naming rules are pure and are
//! tested against a recorded `makemkvcon -r info disc:0`. An actual rip needs a disc
//! in the drive, which is a human's check. What is not ported yet is listed in
//! docs/RipDisc.md.

use crate::cmd_name::utc_stamp;
use crate::config::Config;
use crate::naming::episode_tag;
use crate::proc::{run_logged, LogFile, Progress};
use crate::tools::Tools;
use anyhow::Result;
use regex::{Captures, Regex};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::LazyLock;
use std::time::SystemTime;

/// The options `rip` takes on the command line.
#[derive(Debug, clap::Args)]
pub struct Options {
    /// Name the output folder instead of using the disc label. An existing folder is
    /// reused, so every disc of a season lands in one folder.
    #[arg(long)]
    pub title: Option<String>,
    /// The first episode number on the disc: renames the ripped files to E<nn>.mkv,
    /// in MakeMKV title order. 0 keeps MakeMKV's names.
    #[arg(long, default_value_t = 0)]
    pub index: u32,
    /// Drive letter, for the messages. MakeMKV reads the first drive (disc:0), as
    /// RipDisc.ps1 does.
    #[arg(long)]
    pub drive: Option<String>,
}

// MakeMKV's robot-mode TINFO attribute ids that the title table reads.
const CHAPTERS: u32 = 8;
const DURATION: u32 = 9;
const SOURCE: u32 = 16;

static TINFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^TINFO:(\d+),(\d+),\d+,"([^"]*)""#).unwrap());
static DRV_0: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"DRV:0,\d+,\d+,\d+,"([^"]+)","([^"]+)""#).unwrap());
static LONG_DURATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+):(\d{2}):(\d{2})$").unwrap());
static SHORT_DURATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+):(\d{2})$").unwrap());
static WHITESPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static TITLE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.*?)(_t\d+)$").unwrap());
static TITLE_INDEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"_t(\d+)\.[^.]+$").unwrap());

/// Whether a title is kept by this run's `--minlength`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rip {
    Yes,
    No,
    /// The duration did not parse, so the title is not judged.
    Unknown,
}

impl Rip {
    pub fn as_str(self) -> &'static str {
        match self {
            Rip::Yes => "yes",
            Rip::No => "no",
            Rip::Unknown => "?",
        }
    }
}

/// One row of the title table, as MakeMKV reported it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    pub id: u32,
    /// Kept as MakeMKV wrote it, so titles.txt matches the disc's own report.
    pub duration: String,
    pub chapters: String,
    pub source: String,
    pub rip: Rip,
}

/// One title per `TINFO` id, in id order: the order MakeMKV writes its files in.
pub fn parse_titles(info: &str, min_length: u32) -> Vec<Title> {
    let mut by_id: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
    for caps in info.lines().filter_map(|l| TINFO.captures(l)) {
        let (Ok(id), Ok(attribute)) = (caps[1].parse::<u32>(), caps[2].parse::<u32>()) else {
            continue;
        };
        if [CHAPTERS, DURATION, SOURCE].contains(&attribute) {
            by_id
                .entry(id)
                .or_default()
                .insert(attribute, caps[3].to_string());
        }
    }
    by_id
        .into_iter()
        .map(|(id, attrs)| title_from(id, &attrs, min_length))
        .collect()
}

fn title_from(id: u32, attrs: &BTreeMap<u32, String>, min_length: u32) -> Title {
    let field = |attribute: u32| attrs.get(&attribute).cloned().unwrap_or_default();
    let duration = field(DURATION);
    let rip = match duration_seconds(&duration) {
        None => Rip::Unknown,
        Some(seconds) if seconds >= min_length => Rip::Yes,
        Some(_) => Rip::No,
    };
    Title {
        id,
        chapters: field(CHAPTERS),
        source: field(SOURCE),
        duration,
        rip,
    }
}

/// `1:10:27` or `3:41`, in seconds. `None` for anything else, so a duration that
/// did not parse is never taken for zero.
pub fn duration_seconds(text: &str) -> Option<u32> {
    let seconds = match LONG_DURATION.captures(text) {
        Some(c) => hms_seconds(&c)?,
        None => ms_seconds(text)?,
    };
    u32::try_from(seconds).ok()
}

fn hms_seconds(c: &Captures) -> Option<u64> {
    Some(
        c[1].parse::<u64>().ok()? * 3600
            + c[2].parse::<u64>().ok()? * 60
            + c[3].parse::<u64>().ok()?,
    )
}

fn ms_seconds(text: &str) -> Option<u64> {
    let c = SHORT_DURATION.captures(text)?;
    Some(c[1].parse::<u64>().ok()? * 60 + c[2].parse::<u64>().ok()?)
}

/// The disc's volume label, from the `DRV:0` line. `None` when the drive has no
/// usable label.
pub fn disc_label(info: &str) -> Option<String> {
    let caps = info.lines().find_map(|l| DRV_0.captures(l))?;
    let label = caps[2].trim();
    (!label.is_empty()).then(|| label.to_string())
}

/// A name safe for a folder: illegal characters removed, runs of whitespace
/// turned into `_`.
pub fn clean_title(raw: &str) -> String {
    let stripped: String = raw
        .chars()
        .filter(|c| !"\\/:*?\"<>|".contains(*c))
        .collect();
    WHITESPACE.replace_all(&stripped, "_").into_owned()
}

/// The output folder's name: `-Title` if given, else the disc label, else a
/// `Movie_<stamp>` name for a disc with no label.
pub fn folder_name(title: Option<&str>, label: Option<&str>, stamp: &str) -> String {
    let title = title.map(clean_title).and_then(usable_folder);
    let label = label.map(clean_title).and_then(usable_folder);
    match (title, label) {
        (Some(title), _) => title,
        (None, Some(label)) => label,
        (None, None) => format!("Movie_{stamp}"),
    }
}

/// A cleaned name that can be a folder of its own. Empty, `.` and `..` would point
/// the rip at `VideoRoot` or above.
fn usable_folder(name: String) -> Option<String> {
    (!name.is_empty() && name != "." && name != "..").then_some(name)
}

/// The name a ripped file gets in the output folder. A name already taken gets a
/// disc counter: `C1_t00.mkv` becomes `C1_d2_t00.mkv`. The counter goes before the
/// `_tNN` part, because that suffix is what the title order is read from.
pub fn staged_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(dot) => (&name[..dot], &name[dot..]),
        None => (name, ""),
    };
    let mut disc = 1;
    loop {
        disc += 1;
        let candidate = match TITLE_SUFFIX.captures(stem) {
            Some(c) => format!("{}_d{disc}{}{ext}", &c[1], &c[2]),
            None => format!("{stem}_d{disc}{ext}"),
        };
        if !taken(&candidate) {
            return candidate;
        }
    }
}

/// The title number in a raw file name: `C1_d2_t03.mkv` is 3. `None` once the file
/// has been renamed to `E<nn>.mkv`.
pub fn title_index(name: &str) -> Option<u32> {
    TITLE_INDEX.captures(name)?[1].parse().ok()
}

/// The renames `--index` asks for. `blocked` names the target that already exists:
/// renaming stops there rather than scattering the rest across free numbers.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EpisodeRenames {
    pub done: Vec<(String, String)>,
    pub blocked: Option<String>,
}

/// Plans `E<nn>.mkv` names for this disc's files, in name order, starting at `first`.
/// A file already named as an episode is left alone.
pub fn plan_episode_renames(
    names: &[String],
    first: u32,
    taken: impl Fn(&str) -> bool,
) -> EpisodeRenames {
    // Title order first: a disc counter (`C1_d2_t01`) must not sort ahead of `C1_t00`.
    let mut sorted: Vec<&String> = names.iter().collect();
    sorted.sort_by_cached_key(|n| (title_index(n), n.to_lowercase()));
    let mut plan = EpisodeRenames::default();
    let mut episode = first;
    for name in sorted {
        let stem = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(stem, _)| stem);
        if episode_tag(stem).is_some() {
            continue;
        }
        let target = format!("E{episode:02}.mkv");
        if taken(&target) {
            plan.blocked = Some(target);
            break;
        }
        plan.done.push((name.clone(), target));
        episode += 1;
    }
    plan
}

/// The DVD opening mode in force, from MakeMKV's settings.conf. MakeMKV's default is
/// named when the file is missing or says nothing about DVDs.
pub fn opening_mode(settings: Option<&str>) -> String {
    let Some(text) = settings else {
        return "MakeMKV default (no settings.conf)".to_string();
    };
    let dvd: Vec<&str> = text
        .lines()
        .filter(|l| l.to_lowercase().contains("dvd"))
        .map(str::trim)
        .collect();
    if dvd.is_empty() {
        "MakeMKV default (settings.conf says nothing about DVDs)".to_string()
    } else {
        dvd.join("; ")
    }
}

/// The title table as titles.txt and the console show it.
pub fn title_table(titles: &[Title]) -> String {
    let header = ["Title", "Duration", "Chapters", "Source", "Rip"];
    let rows: Vec<[String; 5]> = titles
        .iter()
        .map(|t| {
            [
                format!("t{:02}", t.id),
                t.duration.clone(),
                t.chapters.clone(),
                t.source.clone(),
                t.rip.as_str().to_string(),
            ]
        })
        .collect();
    let mut widths = header.map(|h| h.chars().count());
    for row in &rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.chars().count());
        }
    }
    let line = |cells: &[&str]| {
        let padded: Vec<String> = cells
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{c:<w$}", w = widths[i]))
            .collect();
        format!("{}\n", padded.join("  ").trim_end())
    };
    let mut out = line(&header);
    for row in &rows {
        out.push_str(&line(&row.each_ref().map(String::as_str)));
    }
    out
}

/// `YYYYMMDD_HHMMSS`, for folder names, from `utc_stamp`'s text
/// ("YYYY-MM-DD HH:MM:SS UTC"): the first 19 characters are the time.
fn folder_stamp(stamp: &str) -> String {
    stamp
        .chars()
        .take(19)
        .filter(|c| *c != '-' && *c != ':')
        .map(|c| if c == ' ' { '_' } else { c })
        .collect()
}

fn mkv_names(dir: &Path) -> Result<Vec<String>> {
    let mut names: Vec<String> = fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("mkv"))
        })
        .filter(|n| dir.join(n).is_file())
        .collect();
    names.sort_by_cached_key(|n| n.to_lowercase());
    Ok(names)
}

fn read_disc_info(makemkv: &Path) -> Result<String> {
    let path = std::env::temp_dir().join(format!("dvdrip-info-{}.txt", std::process::id()));
    let mut log = LogFile::create(&path)?;
    let args = vec![
        OsString::from("-r"),
        OsString::from("info"),
        OsString::from("disc:0"),
    ];
    let code = run_logged(makemkv, &args, &mut log, "disc info", Progress::Off)?;
    drop(log);
    let text = String::from_utf8_lossy(&fs::read(&path)?).into_owned();
    let _ = fs::remove_file(&path);
    if code != 0 {
        println!("{}", t!("rip.info_exit", code = code));
    }
    Ok(text)
}

/// MakeMKV's settings.conf, if there is one.
fn makemkv_settings() -> Option<String> {
    let appdata = std::env::var_os("APPDATA")?;
    fs::read_to_string(Path::new(&appdata).join("MakeMKV").join("settings.conf")).ok()
}

/// The output folder: created if new; reused with `--title`; otherwise a stamped
/// sibling, so a disc with the same label as an earlier one does not collide.
/// Returns the folder and whether this run created it.
fn prepare_folder(folder: &Path, explicit_title: bool, stamp: &str) -> Result<(PathBuf, bool)> {
    if !folder.exists() {
        fs::create_dir_all(folder)?;
        return Ok((folder.to_path_buf(), true));
    }
    if explicit_title {
        println!("{}", t!("rip.folder_exists", path = folder.display()));
        return Ok((folder.to_path_buf(), false));
    }
    let mut stamped = folder.as_os_str().to_os_string();
    stamped.push(format!("_{}", folder_stamp(stamp)));
    let dir = PathBuf::from(stamped);
    let created = !dir.exists();
    fs::create_dir_all(&dir)?;
    Ok((dir, created))
}

/// Appends the title table to titles.txt, as RipDisc.ps1 does: every rip records
/// what MakeMKV reported, even if the rip then fails.
fn append_titles(
    folder: &Path,
    label: Option<&str>,
    min_length: u32,
    index: u32,
    stamp: &str,
    mode: &str,
    table: &str,
) -> Result<()> {
    let path = folder.join("titles.txt");
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(
        file,
        "Disc label: {}   Ripped: {stamp}   MinLength: {min_length} s   Index: {index}",
        label.unwrap_or_default(),
    )?;
    writeln!(file, "DVD opening mode: {mode}")?;
    write!(file, "{table}")?;
    println!("{}", t!("rip.title_table_appended", path = path.display()));
    Ok(())
}

/// Runs the rip command. Returns exit code 1 when MakeMKV produced no file.
pub fn run(cfg: &Config, tools: &Tools, opts: &Options) -> Result<ExitCode> {
    let makemkv = tools.require("MakeMKV", "MakeMKV_Exe")?;
    let drive = opts
        .drive
        .clone()
        .unwrap_or_else(|| cfg.drive_letter.clone());
    // One reading of the clock, used for every timestamp this run writes.
    let stamp = utc_stamp(SystemTime::now());
    let info = read_disc_info(&makemkv)?;
    let label = disc_label(&info);
    let title = opts.title.as_deref().filter(|t| !t.is_empty());

    println!("=====================================================");
    let label_text = match label.as_deref() {
        Some(text) => text.to_string(),
        None => t!("rip.no_label").to_string(),
    };
    println!(
        "{}",
        t!("rip.drive_disc_label", drive = drive, label = label_text)
    );
    let name = folder_name(title, label.as_deref(), &folder_stamp(&stamp));
    let (folder, created) = prepare_folder(&cfg.video_root.join(&name), title.is_some(), &stamp)?;
    println!("{}", t!("rip.raw_folder", path = folder.display()));

    let titles = parse_titles(&info, cfg.min_length_seconds);
    if titles.is_empty() {
        println!("{}", t!("rip.no_title_table"));
    } else {
        let table = title_table(&titles);
        print!("{table}");
        let mode = opening_mode(makemkv_settings().as_deref());
        append_titles(
            &folder,
            label.as_deref(),
            cfg.min_length_seconds,
            opts.index,
            &stamp,
            &mode,
            &table,
        )?;
    }

    let stage = folder.join("_rip");
    if stage.exists() {
        fs::remove_dir_all(&stage)?;
    }
    fs::create_dir_all(&stage)?;
    let mut log = LogFile::append(&folder.join("rip-log.txt"))?;
    log.line(&format!(
        "##### RipDisc {stamp}   disc label: {}   MinLength: {} s",
        label.as_deref().unwrap_or_default(),
        cfg.min_length_seconds
    ));
    println!("{}", t!("rip.ripping"));
    let args = vec![
        OsString::from("mkv"),
        OsString::from("disc:0"),
        OsString::from("all"),
        stage.clone().into_os_string(),
        OsString::from(format!("--minlength={}", cfg.min_length_seconds)),
    ];
    let code = run_logged(&makemkv, &args, &mut log, "rip", Progress::Off)?;
    drop(log);
    println!("{}", t!("rip.makemkv_exit", code = code));

    let ripped = mkv_names(&stage)?;
    if ripped.is_empty() {
        println!("{}", t!("rip.no_main_feature"));
        let _ = fs::remove_dir_all(&stage);
        // Only throw the folder away if this run created it: with --title it may hold
        // earlier discs of the same season.
        if created {
            let _ = fs::remove_dir_all(&folder);
        }
        return Ok(ExitCode::from(1));
    }

    let mut produced = Vec::new();
    for name in &ripped {
        let target = staged_name(name, |n| folder.join(n).exists());
        fs::rename(stage.join(name), folder.join(&target))?;
        if &target != name {
            println!("{}", t!("rip.renamed_taken", from = name, to = target));
        }
        produced.push(target);
    }
    fs::remove_dir_all(&stage)?;

    if opts.index > 0 {
        println!("=====================================================");
        println!(
            "{}",
            t!("rip.renaming_from", index = format!("{:02}", opts.index))
        );
        let plan = plan_episode_renames(&produced, opts.index, |n| folder.join(n).exists());
        for (from, to) in &plan.done {
            fs::rename(folder.join(from), folder.join(to))?;
            println!("{}", t!("rip.renamed", from = from, to = to));
            if let Some(slot) = produced.iter_mut().find(|n| n.as_str() == from.as_str()) {
                *slot = to.clone();
            }
        }
        if let Some(target) = &plan.blocked {
            println!("{}", t!("rip.rename_blocked", target = target));
        }
        if plan.done.is_empty() && plan.blocked.is_none() {
            println!("{}", t!("rip.nothing_to_rename"));
        }
    }

    println!("=====================================================");
    println!("{}", t!("rip.completed"));
    for name in &produced {
        println!("{}", t!("rip.produced", name = name));
    }
    println!(
        "{}",
        t!("rip.rip_log", path = folder.join("rip-log.txt").display())
    );
    println!("=====================================================");
    Ok(ExitCode::SUCCESS)
}

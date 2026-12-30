//! `dvdrip name-episodes`: classify and number the raw titles in one season folder.
//! Dry run by default; `--execute` renames, and refuses to start when a target
//! already exists. Nothing is ever deleted.

use crate::config::Config;
use crate::episodes::facts::{format_length, Thresholds, Title};
use crate::episodes::plan::{plan, Plan, Planned, Step};
use crate::episodes::rules::classify;
use crate::mkv;
use crate::naming;
use crate::tools::Tools;
use anyhow::{bail, Context, Result};
use regex::Regex;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The options `name-episodes` takes on the command line.
#[derive(Debug, Clone)]
pub struct Options {
    pub dir_name: String,
    /// First episode number for unnumbered titles; 0 continues from the highest.
    pub index: u32,
    pub execute: bool,
    /// Look under this folder instead of `VideoRoot`.
    pub root: Option<PathBuf>,
}

static TITLE_INDEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"_t(\d+)$").expect("static pattern"));

/// `MakeMKV` encodes the title index as `_t<nn>`, which is disc order. A file
/// renamed by hand has no index and sorts last.
pub fn title_order(base_name: &str) -> u32 {
    TITLE_INDEX
        .captures(base_name)
        .and_then(|c| c[1].parse().ok())
        .unwrap_or(10_000)
}

/// The `.mkv` files directly in `dir`, in disc order and then by name.
pub fn season_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        let is_mkv = path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("mkv"));
        if is_mkv {
            files.push(path);
        }
    }
    files.sort_by_cached_key(|p| {
        let base = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        (title_order(base), file_name(p).to_lowercase())
    });
    Ok(files)
}

/// Splits the files into `(settled, busy)`. A file written within `stable` of `now`
/// is busy: a rip may still be writing it, and it reads as zero length until then.
/// A modification time in the future is busy too.
pub fn split_settled(
    files: Vec<PathBuf>,
    now: SystemTime,
    stable: Duration,
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    files.into_iter().partition(|p| {
        let modified = fs::metadata(p).and_then(|m| m.modified());
        match modified {
            Ok(time) => matches!(now.duration_since(time), Ok(age) if age >= stable),
            // Unreadable metadata is not proof the file is finished.
            Err(_) => false,
        }
    })
}

/// One title as the report shows it: its name, length in seconds and chapter count.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub name: String,
    pub seconds: f64,
    pub chapters: usize,
}

/// The header and the list of files skipped as busy, printed before anything else.
pub fn header(show: &str, season: u32, folder: &Path, skipped: &[String]) -> String {
    let rule = "=".repeat(53);
    let mut out = format!(
        "{rule}\n {show} - season {season}\n Folder: {}\n{rule}\n",
        folder.display()
    );
    for name in skipped {
        out.push_str(&format!(" Skipping (still being written): {name}\n"));
    }
    out
}

/// The report the command prints before it acts: titles, check list, plan.
pub fn render(shown: &[Shown], result: &Plan) -> String {
    let mut out = String::from("\n--- titles ---\n");
    for (title, item) in shown.iter().zip(&result.items) {
        out.push_str(&format!(
            " {:<16} {}  {:>3} ch  {:<9} {}\n",
            title.name,
            format_length(title.seconds),
            title.chapters,
            format!("{:?}", item.kind),
            item.evidence
        ));
    }
    if !result.warnings.is_empty() {
        out.push_str("\n--- check ---\n");
        for w in &result.warnings {
            out.push_str(&format!(" ! {w}\n"));
        }
    }
    out.push_str("\n--- plan ---\n");
    for item in &result.items {
        out.push_str(&plan_line(item));
    }
    out
}

/// One line of the plan section: what happens to this title, or why it is left alone.
fn plan_line(item: &Planned) -> String {
    match &item.step {
        Step::LeftAlone(reason) => format!(" {:<16} LEFT ALONE - {reason}\n", item.name),
        Step::AlreadyCorrect => format!(" {:<16} already correct\n", item.name),
        Step::Rename(target) => format!(" {:<16} -> {target}\n", item.name),
    }
}

/// Targets already on disk that a rename would overwrite. A title whose target is
/// its own path is not a blocker.
pub fn blockers(folder: &Path, plan: &Plan) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for item in &plan.items {
        let Step::Rename(target) = &item.step else {
            continue;
        };
        let dest = folder.join(target);
        if dest.exists() && dest != folder.join(&item.name) {
            problems.push(format!("target already exists: {}", dest.display()));
        }
        // Two titles to one name would overwrite each other. NTFS names ignore case.
        let key = target.to_lowercase();
        if seen.contains(&key) {
            problems.push(format!("two titles would both be renamed to {target}"));
        }
        seen.push(key);
    }
    problems
}

/// `yyyy-mm-dd hh:mm:ss UTC`, for the rename log. The crate has no date
/// dependency, and the log's time only needs to order the runs.
pub fn utc_stamp(now: SystemTime) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string()
}

/// Runs the command. Returns the exit code; errors are for things that stop the run.
pub fn run(cfg: &Config, tools: &Tools, opts: &Options) -> Result<ExitCode> {
    let root = opts.root.clone().unwrap_or_else(|| cfg.video_root.clone());
    let folder = root.join(&opts.dir_name);
    if !folder.is_dir() {
        bail!("folder not found: {}", folder.display());
    }
    let Some(series) = naming::series_info(&opts.dir_name) else {
        bail!(
            "'{}' doesn't look like a season folder (expected <Show>_S<season>).",
            opts.dir_name
        );
    };

    let files = season_files(&folder)?;
    if files.is_empty() {
        println!("No mkv files directly in {}.", folder.display());
        return Ok(ExitCode::SUCCESS);
    }

    let (settled, busy) = split_settled(
        files,
        SystemTime::now(),
        Duration::from_secs(u64::from(cfg.stable_seconds)),
    );
    let skipped: Vec<String> = busy.iter().map(|p| file_name(p)).collect();
    print!("{}", header(&series.show, series.season, &folder, &skipped));
    if settled.is_empty() {
        println!("\nNothing settled enough to look at yet.");
        return Ok(ExitCode::SUCCESS);
    }

    let mut titles = Vec::new();
    let mut shown = Vec::new();
    for path in &settled {
        let facts =
            mkv::facts_for(path, tools).with_context(|| format!("reading {}", path.display()))?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let len_bytes = fs::metadata(path)?.len();
        shown.push(Shown {
            name: file_name(path),
            seconds: facts.duration.max(0.0),
            chapters: facts.chapters,
        });
        titles.push(Title {
            name: file_name(path),
            len_bytes,
            tag: naming::episode_tag(stem),
            facts,
        });
    }

    let thresholds = Thresholds::from_config(cfg);
    let result = plan(
        classify(&titles, &thresholds),
        opts.index,
        thresholds.tolerance,
    );
    print!("{}", render(&shown, &result));

    let actions: Vec<&Planned> = result
        .items
        .iter()
        .filter(|p| matches!(p.step, Step::Rename(_)))
        .collect();
    if actions.is_empty() {
        println!("\nNothing to do.");
        return Ok(ExitCode::SUCCESS);
    }
    if !opts.execute {
        println!("\nDry run. Re-run with --execute to apply.");
        return Ok(ExitCode::SUCCESS);
    }

    let blocked = blockers(&folder, &result);
    if !blocked.is_empty() {
        println!();
        for b in &blocked {
            println!(" {b}");
        }
        println!("Nothing moved.");
        return Ok(ExitCode::from(1));
    }

    apply(&folder, &actions, opts.index)?;
    Ok(ExitCode::SUCCESS)
}

/// Moves each file to its target and appends every move to `rename-log.txt`.
fn apply(folder: &Path, actions: &[&Planned], index: u32) -> Result<()> {
    let log_path = folder.join("rename-log.txt");
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    writeln!(
        log,
        "# NameEpisodes {}  Index={index}",
        utc_stamp(SystemTime::now())
    )?;

    println!("\n--- applying ---");
    for item in actions {
        let Step::Rename(target) = &item.step else {
            continue;
        };
        let dest = folder.join(target);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(folder.join(&item.name), &dest)
            .with_context(|| format!("moving {}", item.name))?;
        writeln!(log, "{} -> {target}", item.name)?;
        println!(" {:<16} -> {target}", item.name);
    }
    println!("\nLog: {}", log_path.display());
    Ok(())
}

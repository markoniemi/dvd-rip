//! Runs an external tool, writes every line it prints to a log, and returns its
//! exit code. stdout and stderr are read at once, so neither pipe can fill and
//! block the tool. Each line is decoded lossily: tool output is not guaranteed
//! UTF-8, and a stray byte must not panic.

use anyhow::{Context, Result};
use regex::Regex;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{mpsc, LazyLock};
use std::thread;

/// Where a run's output goes. Every line is written here, whatever the console
/// shows.
pub struct LogFile {
    writer: Box<dyn Write>,
}

impl LogFile {
    /// Create (or truncate) the log at `path`.
    pub fn create(path: &Path) -> Result<LogFile> {
        let file = File::create(path).with_context(|| format!("creating {}", path.display()))?;
        Ok(LogFile {
            writer: Box::new(file),
        })
    }

    /// Open `path` for appending, creating it when missing.
    pub fn append(path: &Path) -> Result<LogFile> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .with_context(|| format!("opening {}", path.display()))?;
        Ok(LogFile {
            writer: Box::new(file),
        })
    }

    pub fn from_writer(writer: Box<dyn Write>) -> LogFile {
        LogFile { writer }
    }

    /// Writes one line. Errors are swallowed: a log that cannot be written must not
    /// stop the run it records.
    pub fn line(&mut self, text: &str) {
        let _ = writeln!(self.writer, "{text}");
    }
}

/// `Off` shows nothing on the console. `Percent` shows one in-place percentage
/// line, at 5-point steps, for HandBrake's `task N of M, P %` progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Off,
    Percent,
}

static PERCENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"task \d+ of \d+, (\d+(?:\.\d+)?) %").unwrap());

struct Line {
    from_stderr: bool,
    text: String,
}

/// Reads one pipe to its end. `\r` and `\n` both end a line, because HandBrake
/// rewrites its progress line with `\r`.
fn spawn_reader<R: Read + Send + 'static>(source: R, from_stderr: bool, tx: mpsc::Sender<Line>) {
    thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let decoded = String::from_utf8_lossy(&buf);
            for piece in decoded.split(['\r', '\n']).filter(|s| !s.is_empty()) {
                let line = Line {
                    from_stderr,
                    text: piece.to_string(),
                };
                if tx.send(line).is_err() {
                    return;
                }
            }
        }
    });
}

/// Run `exe` with `args`, log every line of its output, and return its exit
/// code (-1 when it was killed by a signal).
pub fn run_logged(
    exe: &Path,
    args: &[OsString],
    log: &mut LogFile,
    label: &str,
    progress: Progress,
) -> Result<i32> {
    let mut child = Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("starting {}", exe.display()))?;

    let stdout = child.stdout.take().context("tool stdout was not piped")?;
    let stderr = child.stderr.take().context("tool stderr was not piped")?;
    let (tx, rx) = mpsc::channel();
    spawn_reader(stdout, false, tx.clone());
    spawn_reader(stderr, true, tx);

    // Ends once both readers have finished and dropped their senders.
    let mut shown_step: Option<u32> = None;
    for line in rx {
        log.line(&line.text);
        if progress == Progress::Percent && !line.from_stderr {
            if let Some(pct) = percent_of(&line.text) {
                let step = (pct as u32 / 5) * 5;
                if shown_step.is_none_or(|shown| step > shown) {
                    shown_step = Some(step);
                    print!("\r  {label} {step}%");
                    let _ = io::stdout().flush();
                }
            }
        }
    }
    if shown_step.is_some() {
        println!();
    }

    let status = child
        .wait()
        .with_context(|| format!("waiting for {}", exe.display()))?;
    Ok(status.code().unwrap_or(-1))
}

fn percent_of(line: &str) -> Option<f64> {
    PERCENT.captures(line)?.get(1)?.as_str().parse().ok()
}

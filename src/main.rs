#![warn(clippy::all)]

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use dvdrip::cmd_convert;
use dvdrip::cmd_name;
use dvdrip::cmd_rip;
use dvdrip::config::Config;
use dvdrip::install;
use dvdrip::tools::Tools;
use std::path::PathBuf;
use std::process::{Command as Process, ExitCode};

/// Rip DVDs with MakeMKV, encode them to H.265 and name the episodes.
#[derive(Parser)]
#[command(name = "dvdrip", version)]
struct Cli {
    /// Folder that holds config.toml. Defaults to the current folder.
    #[arg(long, global = true, value_name = "DIR")]
    config_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show where each tool was found, or where it was looked for.
    Doctor,

    /// Name the raw titles in a season folder by the arithmetic of their chapter marks.
    /// Dry run unless --execute is given.
    NameEpisodes {
        /// The season folder, by name (for example The_Crown_S01).
        #[arg(long)]
        dir_name: String,
        /// The first episode number in the folder. Without it, numbering continues
        /// from the highest E## file already there.
        #[arg(long, default_value_t = 0)]
        index: u32,
        /// Apply the plan. Without it the command only prints what it would do.
        #[arg(long)]
        execute: bool,
        /// Look under this folder instead of VideoRoot (a staging folder).
        #[arg(long, value_name = "DIR")]
        root: Option<PathBuf>,
    },

    /// Encode pending raw rips to H.265 and OCR their subtitles.
    /// Skips raw files that already have a .converted marker.
    Convert(#[command(flatten)] cmd_convert::Options),

    /// Rip a disc to a raw folder under VideoRoot, with MakeMKV.
    Rip(#[command(flatten)] cmd_rip::Options),

    /// Install the missing tools with winget.
    InstallTools {
        /// Do not install MakeMKV.
        #[arg(long)]
        skip_makemkv: bool,
        /// Do not install HandBrakeCLI.
        #[arg(long)]
        skip_handbrake: bool,
        /// Do not install MKVToolNix.
        #[arg(long)]
        skip_mkvtoolnix: bool,
        /// Do not install Subtitle Edit.
        #[arg(long)]
        skip_subtitle_edit: bool,
        /// Do not install Tesseract OCR.
        #[arg(long)]
        skip_tesseract: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(2)
        }
    }
}

fn rip(cfg: &Config, opts: cmd_rip::Options) -> Result<ExitCode> {
    let tools = Tools::resolve(cfg);
    cmd_rip::run(cfg, &tools, &opts)
}

fn convert(cfg: &Config, opts: cmd_convert::Options) -> Result<ExitCode> {
    let tools = Tools::resolve(cfg);
    cmd_convert::run(cfg, &tools, &opts)
}

fn name_episodes(
    cfg: &Config,
    dir_name: String,
    index: u32,
    execute: bool,
    root: Option<PathBuf>,
) -> Result<ExitCode> {
    let tools = Tools::resolve(cfg);
    let opts = cmd_name::Options {
        dir_name,
        index,
        execute,
        root,
    };
    cmd_name::run(cfg, &tools, &opts)
}

fn run() -> Result<ExitCode> {
    let cli = Cli::parse();
    let config_dir = match cli.config_dir {
        Some(dir) => dir,
        None => std::env::current_dir()?,
    };
    let cfg = Config::load(&config_dir)?;

    match cli.command {
        Command::Doctor => {
            let tools = Tools::resolve(&cfg);
            print!("{}", tools.report(&config_dir));
            Ok(if tools.missing().is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Convert(opts) => convert(&cfg, opts),
        Command::Rip(opts) => rip(&cfg, opts),
        Command::NameEpisodes {
            dir_name,
            index,
            execute,
            root,
        } => name_episodes(&cfg, dir_name, index, execute, root),
        Command::InstallTools {
            skip_makemkv,
            skip_handbrake,
            skip_mkvtoolnix,
            skip_subtitle_edit,
            skip_tesseract,
        } => {
            let mut skipped = Vec::new();
            for (flag, key) in [
                (skip_makemkv, "makemkv"),
                (skip_handbrake, "handbrake"),
                (skip_mkvtoolnix, "mkvtoolnix"),
                (skip_subtitle_edit, "subtitle-edit"),
                (skip_tesseract, "tesseract"),
            ] {
                if flag {
                    skipped.push(key);
                }
            }

            let tools = Tools::resolve(&cfg);
            let packages = install::plan(&tools, &skipped);
            if packages.is_empty() {
                println!("Every tool is already installed, or skipped.");
            } else {
                which::which("winget").map_err(|_| {
                    anyhow!("winget not found. Install 'App Installer' from the Microsoft Store.")
                })?;
            }
            let failed = install::failed_installs(&packages, |pkg| {
                println!("Installing {} ({})...", pkg.label, pkg.winget_id);
                let result = Process::new("winget")
                    .args([
                        "install",
                        "--id",
                        pkg.winget_id,
                        "-e",
                        "--accept-package-agreements",
                        "--accept-source-agreements",
                    ])
                    .status();
                match result {
                    Ok(status) if status.success() => true,
                    Ok(status) => {
                        eprintln!("winget failed for {} (exit {status}).", pkg.label);
                        false
                    }
                    Err(err) => {
                        eprintln!("could not run winget for {}: {err}", pkg.label);
                        false
                    }
                }
            });

            // Look again after the installs, so the warning reflects the result.
            let after = Tools::resolve(&cfg);
            if let Some(warning) = install::seconv_warning(&after, &skipped) {
                println!("{warning}");
            }
            if failed.is_empty() {
                Ok(ExitCode::SUCCESS)
            } else {
                eprintln!("not installed: {}", failed.join(", "));
                Ok(ExitCode::from(1))
            }
        }
    }
}

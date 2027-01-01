//! Finds the external tools. For each tool the first hit wins, in this order:
//! the path `config.toml` names, then PATH, then the default install path.
//! Nothing else is searched.

use crate::config::{Config, CONFIG_FILE};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    ConfigFile,
    Path,
    DefaultInstall,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingTool {
    pub name: &'static str,
    pub config_key: &'static str,
}

#[derive(Debug, Clone)]
pub struct Tool {
    pub name: &'static str,
    pub exe: &'static str,
    pub config_key: &'static str,
    pub default_path: PathBuf,
    /// Every place that was looked, in order, for the doctor report.
    pub searched: Vec<String>,
    pub found: Option<Found>,
}

#[derive(Debug, Clone)]
pub struct Tools {
    pub tools: Vec<Tool>,
}

struct Spec {
    name: &'static str,
    exe: &'static str,
    config_key: &'static str,
    default_path: &'static str,
}

const SPECS: [Spec; 6] = [
    Spec {
        name: "MakeMKV",
        exe: "makemkvcon64.exe",
        config_key: "MakeMKV_Exe",
        default_path: r"C:\Program Files (x86)\MakeMKV\makemkvcon64.exe",
    },
    Spec {
        name: "HandBrakeCLI",
        exe: "HandBrakeCLI.exe",
        config_key: "HandBrake_Exe",
        default_path: r"C:\Program Files\HandBrake\HandBrakeCLI.exe",
    },
    Spec {
        name: "seconv",
        exe: "seconv.exe",
        config_key: "Seconv_Exe",
        default_path: r"C:\Program Files\Subtitle Edit\seconv.exe",
    },
    Spec {
        name: "mkvmerge",
        exe: "mkvmerge.exe",
        config_key: "MkvMerge_Exe",
        default_path: r"C:\Program Files\MKVToolNix\mkvmerge.exe",
    },
    Spec {
        name: "mkvextract",
        exe: "mkvextract.exe",
        config_key: "MkvExtract_Exe",
        default_path: r"C:\Program Files\MKVToolNix\mkvextract.exe",
    },
    Spec {
        name: "tesseract",
        exe: "tesseract.exe",
        config_key: "TesseractDir",
        default_path: r"C:\Program Files\Tesseract-OCR\tesseract.exe",
    },
];

/// The path `config.toml` names for this tool, if it names one.
fn configured_path(cfg: &Config, config_key: &str) -> Option<PathBuf> {
    match config_key {
        "MakeMKV_Exe" => cfg.makemkv_exe.clone(),
        "HandBrake_Exe" => cfg.handbrake_exe.clone(),
        "Seconv_Exe" => cfg.seconv_exe.clone(),
        "MkvMerge_Exe" => cfg.mkvmerge_exe.clone(),
        "MkvExtract_Exe" => cfg.mkvextract_exe.clone(),
        // TesseractDir is a folder; the tool is the exe inside it.
        "TesseractDir" => cfg
            .tesseract_dir
            .as_ref()
            .map(|dir| dir.join("tesseract.exe")),
        _ => None,
    }
}

impl Tools {
    /// Resolve against the real PATH and the real file system.
    pub fn resolve(cfg: &Config) -> Tools {
        Tools::resolve_with(cfg, |exe| which::which(exe).ok(), |p| p.is_file())
    }

    /// Resolve with PATH lookup and file checks supplied, so tests control both.
    pub fn resolve_with(
        cfg: &Config,
        path_lookup: impl Fn(&str) -> Option<PathBuf>,
        exists: impl Fn(&Path) -> bool,
    ) -> Tools {
        let tools = SPECS
            .iter()
            .map(|spec| {
                let default_path = PathBuf::from(spec.default_path);
                let mut searched = Vec::new();
                let mut found = None;

                if let Some(path) = configured_path(cfg, spec.config_key) {
                    searched.push(format!(
                        "{CONFIG_FILE} {} = {}",
                        spec.config_key,
                        path.display()
                    ));
                    if exists(&path) {
                        found = Some(Found {
                            path,
                            source: Source::ConfigFile,
                        });
                    }
                }
                if found.is_none() {
                    searched.push("PATH".to_string());
                    if let Some(path) = path_lookup(spec.exe) {
                        found = Some(Found {
                            path,
                            source: Source::Path,
                        });
                    }
                }
                if found.is_none() {
                    searched.push(format!("default {}", default_path.display()));
                    if exists(&default_path) {
                        found = Some(Found {
                            path: default_path.clone(),
                            source: Source::DefaultInstall,
                        });
                    }
                }

                Tool {
                    name: spec.name,
                    exe: spec.exe,
                    config_key: spec.config_key,
                    default_path,
                    searched,
                    found,
                }
            })
            .collect();
        Tools { tools }
    }

    /// The resolved path of a tool, by its name (`"mkvmerge"`, `"seconv"`, ...).
    pub fn get(&self, name: &str) -> Option<&Path> {
        self.tools
            .iter()
            .find(|t| t.name == name)
            .and_then(|t| t.found.as_ref())
            .map(|f| f.path.as_path())
    }

    /// The path of a tool a command cannot run without. Its error names the config key
    /// to set, so a missing tool is never a panic or a silent skip.
    pub fn require(&self, name: &str, key: &str) -> anyhow::Result<PathBuf> {
        match self.get(name) {
            Some(path) => Ok(path.to_path_buf()),
            None => anyhow::bail!("{name} not found: set {key} in config.toml, or put it on PATH"),
        }
    }

    pub fn missing(&self) -> Vec<MissingTool> {
        self.tools
            .iter()
            .filter(|t| t.found.is_none())
            .map(|t| MissingTool {
                name: t.name,
                config_key: t.config_key,
            })
            .collect()
    }

    /// The `dvdrip doctor` report: one block per tool.
    pub fn report(&self, config_dir: &Path) -> String {
        let config_file = config_dir.join(CONFIG_FILE);
        let mut out = String::new();
        for tool in &self.tools {
            match &tool.found {
                Some(found) => {
                    let via = match found.source {
                        Source::ConfigFile => format!("from {CONFIG_FILE} ({})", tool.config_key),
                        Source::Path => "from PATH".to_string(),
                        Source::DefaultInstall => "from the default install path".to_string(),
                    };
                    out.push_str(&format!(
                        "{:<12} {}  ({via})\n",
                        tool.name,
                        found.path.display()
                    ));
                }
                None => {
                    out.push_str(&format!("{:<12} MISSING\n", tool.name));
                    out.push_str(&format!(
                        "             looked at: {}\n",
                        tool.searched.join("; ")
                    ));
                    out.push_str(&format!(
                        "             to fix, set {} in {}\n",
                        tool.config_key,
                        config_file.display()
                    ));
                }
            }
        }
        out
    }
}

//! `dvdrip install-tools`: which winget packages to install. The decision is
//! a pure function of the resolved tools and the skip list, so the tests check
//! it without winget.

use crate::tools::Tools;

#[derive(Debug, PartialEq, Eq)]
pub struct Package {
    /// Name used by `--skip-<key>`.
    pub key: &'static str,
    pub label: &'static str,
    pub winget_id: &'static str,
    /// The tool (by `Tools` name) this package provides. The package is
    /// installed only when that tool does not resolve.
    pub tool: &'static str,
}

pub static PACKAGES: [Package; 5] = [
    Package {
        key: "makemkv",
        label: "MakeMKV",
        winget_id: "GuinpinSoft.MakeMKV",
        tool: "MakeMKV",
    },
    Package {
        key: "handbrake",
        label: "HandBrakeCLI",
        winget_id: "HandBrake.HandBrake.CLI",
        tool: "HandBrakeCLI",
    },
    Package {
        key: "mkvtoolnix",
        label: "MKVToolNix",
        winget_id: "MoritzBunkus.MKVToolNix",
        tool: "mkvmerge",
    },
    Package {
        key: "subtitle-edit",
        label: "Subtitle Edit",
        winget_id: "Nikse.SubtitleEdit",
        tool: "seconv",
    },
    Package {
        key: "tesseract",
        label: "Tesseract OCR",
        winget_id: "tesseract-ocr.tesseract",
        tool: "tesseract",
    },
];

/// The packages to install: those whose tool does not resolve and whose key is
/// not in `skipped`, in table order.
pub fn plan(tools: &Tools, skipped: &[&str]) -> Vec<&'static Package> {
    PACKAGES
        .iter()
        .filter(|p| !skipped.contains(&p.key) && tools.get(p.tool).is_none())
        .collect()
}

/// Runs `install` on each package, in order, and returns the labels of those
/// that failed. Every package is attempted, even after a failure.
#[must_use]
pub fn failed_installs<F>(packages: &[&'static Package], mut install: F) -> Vec<&'static str>
where
    F: FnMut(&Package) -> bool,
{
    packages
        .iter()
        .filter(|pkg| !install(pkg))
        .map(|pkg| pkg.label)
        .collect()
}

/// Shown when seconv is still missing and was not skipped. winget's Subtitle
/// Edit may predate `seconv.exe`, which first shipped in 5.4.0-beta5.
pub fn seconv_warning(tools: &Tools, skipped: &[&str]) -> Option<&'static str> {
    if skipped.contains(&"subtitle-edit") || tools.get("seconv").is_some() {
        return None;
    }
    Some(
        "seconv.exe still not found. winget's Subtitle Edit may be older than 5.4.0-beta5, \
         which is when seconv.exe was added. Download a newer installer from \
         https://www.nikse.dk/subtitleedit and set Seconv_Exe in config.toml.",
    )
}

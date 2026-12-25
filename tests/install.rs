use dvdrip::config::Config;
use dvdrip::install::{self, PACKAGES};
use dvdrip::tools::Tools;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn keys(packages: &[&dvdrip::install::Package]) -> Vec<&'static str> {
    packages.iter().map(|p| p.key).collect()
}

#[test]
fn nothing_installed_plans_every_package() {
    let tools = Tools::resolve_with(&Config::default(), |_| None, |_| false);
    let planned = install::plan(&tools, &[]);
    assert_eq!(
        keys(&planned),
        PACKAGES.iter().map(|p| p.key).collect::<Vec<_>>()
    );
}

#[test]
fn present_tool_is_not_reinstalled() {
    let dir = TempDir::new().unwrap();
    let mkvmerge = dir.path().join("mkvmerge.exe");
    std::fs::write(&mkvmerge, b"").unwrap();
    let cfg = Config::from_toml_str(&format!(
        "MkvMerge_Exe = {:?}\n",
        mkvmerge.to_str().unwrap()
    ))
    .unwrap();
    let tools = Tools::resolve_with(&cfg, |_| None, |p: &Path| p == mkvmerge.as_path());

    let planned = install::plan(&tools, &[]);
    assert!(
        !keys(&planned).contains(&"mkvtoolnix"),
        "MKVToolNix is present, so not planned"
    );
    assert!(keys(&planned).contains(&"makemkv"));
}

#[test]
fn skipped_package_is_not_planned_even_when_missing() {
    let tools = Tools::resolve_with(&Config::default(), |_| None, |_| false);
    let planned = install::plan(&tools, &["handbrake", "tesseract"]);
    let names = keys(&planned);
    assert!(!names.contains(&"handbrake"));
    assert!(!names.contains(&"tesseract"));
    assert!(names.contains(&"makemkv"));
}

#[test]
fn seconv_warning_only_when_seconv_missing_and_not_skipped() {
    let none: PathBuf = PathBuf::from(r"C:\nowhere");
    let missing = Tools::resolve_with(&Config::default(), |_| None, |p| p == none.as_path());
    assert!(install::seconv_warning(&missing, &[]).is_some());
    assert!(install::seconv_warning(&missing, &["subtitle-edit"]).is_none());

    let dir = TempDir::new().unwrap();
    let seconv = dir.path().join("seconv.exe");
    std::fs::write(&seconv, b"").unwrap();
    let cfg =
        Config::from_toml_str(&format!("Seconv_Exe = {:?}\n", seconv.to_str().unwrap())).unwrap();
    let present = Tools::resolve_with(&cfg, |_| None, |p| p == seconv.as_path());
    assert!(install::seconv_warning(&present, &[]).is_none());
}

#[test]
fn a_failed_install_is_reported_and_the_rest_still_run() {
    let tools = Tools::resolve_with(&Config::default(), |_| None, |_| false);
    let planned = install::plan(&tools, &[]);
    let first = planned[0];
    let mut attempted = Vec::new();
    let failed = install::failed_installs(&planned, |pkg| {
        attempted.push(pkg.key);
        pkg.key != first.key
    });
    assert_eq!(attempted, keys(&planned), "every package is attempted");
    assert_eq!(failed, vec![first.label]);
}

#[test]
fn all_installs_succeeding_reports_no_failures() {
    let tools = Tools::resolve_with(&Config::default(), |_| None, |_| false);
    let planned = install::plan(&tools, &[]);
    assert!(install::failed_installs(&planned, |_| true).is_empty());
}

use dvdrip::config::Config;
use dvdrip::tools::{MissingTool, Source, Tools};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn no_path(_: &str) -> Option<PathBuf> {
    None
}

fn nothing_exists(_: &Path) -> bool {
    false
}

#[test]
fn defaults_apply_when_no_config_file() {
    let dir = TempDir::new().unwrap();
    let cfg = Config::load(dir.path()).unwrap();
    assert_eq!(cfg, Config::default());
    assert_eq!(cfg.video_root, PathBuf::from(r"I:\Video"));
    assert_eq!(cfg.drive_letter, "J:");
    assert_eq!(cfg.min_length_seconds, 3600);
}

#[test]
fn config_toml_overrides_one_key_only() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("config.toml"), "MinLengthSeconds = 3000\n").unwrap();
    let cfg = Config::load(dir.path()).unwrap();
    assert_eq!(cfg.min_length_seconds, 3000);
    assert_eq!(
        cfg.drive_letter, "J:",
        "a key the file does not name keeps its default"
    );
}

#[test]
fn unknown_keys_are_ignored() {
    let cfg = Config::from_toml_str("SomethingElse = 1\nMinLengthSeconds = 1200\n").unwrap();
    assert_eq!(cfg.min_length_seconds, 1200);
}

#[test]
fn language_list_accepts_array_and_string() {
    let array = Config::from_toml_str("AudioLanguages = [\"fin\", \"eng\"]\n").unwrap();
    assert_eq!(array.audio_languages, vec!["fin", "eng"]);

    let text = Config::from_toml_str("SubtitleLanguages = \"fin, eng\"\n").unwrap();
    assert_eq!(text.subtitle_languages, vec!["fin", "eng"]);
}

#[test]
fn tool_from_config_wins_over_path() {
    let dir = TempDir::new().unwrap();
    let configured = dir.path().join("mkvmerge.exe");
    std::fs::write(&configured, b"").unwrap();
    let cfg = Config::from_toml_str(&format!(
        "MkvMerge_Exe = {:?}\n",
        configured.to_str().unwrap()
    ))
    .unwrap();

    let on_path = PathBuf::from(r"C:\elsewhere\mkvmerge.exe");
    let tools = Tools::resolve_with(
        &cfg,
        |exe| (exe == "mkvmerge.exe").then(|| on_path.clone()),
        |p| p == configured.as_path(),
    );

    let found = tools
        .tools
        .iter()
        .find(|t| t.name == "mkvmerge")
        .unwrap()
        .found
        .clone()
        .unwrap();
    assert_eq!(found.path, configured);
    assert_eq!(found.source, Source::ConfigFile);
}

#[test]
fn tool_falls_back_to_path_then_default_install_path() {
    let cfg = Config::default();

    // PATH has it, so PATH wins over the default install path.
    let on_path = PathBuf::from(r"C:\on\path\mkvmerge.exe");
    let tools = Tools::resolve_with(
        &cfg,
        |exe| (exe == "mkvmerge.exe").then(|| on_path.clone()),
        |_| true,
    );
    let found = tools
        .tools
        .iter()
        .find(|t| t.name == "mkvmerge")
        .unwrap()
        .found
        .clone()
        .unwrap();
    assert_eq!((found.path, found.source), (on_path, Source::Path));

    // Not on PATH, but the default install path exists.
    let default = PathBuf::from(r"C:\Program Files\MKVToolNix\mkvmerge.exe");
    let tools = Tools::resolve_with(&cfg, no_path, |p| p == default.as_path());
    let found = tools
        .tools
        .iter()
        .find(|t| t.name == "mkvmerge")
        .unwrap()
        .found
        .clone()
        .unwrap();
    assert_eq!(
        (found.path, found.source),
        (default, Source::DefaultInstall)
    );
}

#[test]
fn missing_tool_is_reported_with_its_config_key() {
    let tools = Tools::resolve_with(&Config::default(), no_path, nothing_exists);
    let missing = tools.missing();
    assert!(
        missing.contains(&MissingTool {
            name: "seconv",
            config_key: "Seconv_Exe"
        }),
        "seconv should be missing with its config key, got {missing:?}"
    );
    assert_eq!(missing.len(), 6);
}

#[test]
fn path_with_spaces_and_umlauts_is_kept_intact() {
    let dir = TempDir::new().unwrap();
    let odd_dir = dir.path().join("tool dir ä ö");
    std::fs::create_dir(&odd_dir).unwrap();
    let exe = odd_dir.join("seconv.exe");
    std::fs::write(&exe, b"").unwrap();
    let cfg =
        Config::from_toml_str(&format!("Seconv_Exe = {:?}\n", exe.to_str().unwrap())).unwrap();

    let tools = Tools::resolve_with(&cfg, no_path, |p| p == exe.as_path());
    assert_eq!(tools.get("seconv"), Some(exe.as_path()));
}

#[test]
fn doctor_report_names_a_missing_tool_with_its_path_and_config_key() {
    let dir = TempDir::new().unwrap();
    let missing_path = r"C:\definitely\not\here\makemkvcon64.exe";
    let cfg = Config::from_toml_str(&format!("MakeMKV_Exe = {missing_path:?}\n")).unwrap();
    let tools = Tools::resolve_with(&cfg, no_path, nothing_exists);

    let report = tools.report(dir.path());
    let makemkv = report
        .lines()
        .skip_while(|l| !l.starts_with("MakeMKV"))
        .take(3)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(makemkv.contains("MISSING"), "{makemkv}");
    assert!(
        makemkv.contains(missing_path),
        "the path looked at is shown: {makemkv}"
    );
    assert!(
        makemkv.contains("set MakeMKV_Exe"),
        "the fixing key is shown: {makemkv}"
    );
}

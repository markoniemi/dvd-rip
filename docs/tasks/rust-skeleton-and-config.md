---
id: rust-skeleton-and-config
status: in_review
priority: high
kind: feature
---

# rust skeleton and config

First of five entries split out of [`rust-conversion.md`](rust-conversion.md),
which stays the plan of record. This one builds the foundation the other four
consume: the crate, `config.toml`, tool resolution, and the tool runner that
every later command uses.

Nothing here is user-visible on its own. The deliverable is a crate that builds,
a `dvdrip doctor` that reports where each tool was found, and a `dvdrip
install-tools` that replaces `InstallTools.ps1`.

**Depends on:** nothing. This is the first one.

# Implementation Plan

**Goal:** `cargo build` produces `dvdrip.exe` with `doctor` and `install-tools`
working, and the config, tool-lookup and process-running layers that Tasks
4-8 of the parent plan are written against.

**Spec:** [`rust-conversion.md`](rust-conversion.md) — read its **Global
constraints**, **Review focus**, **File structure** and **Tech stack** sections
first. They apply to every step below and are not repeated here.

**Tech stack:** Rust, edition 2021, stable, no MSRV pin. `clap` (derive),
`serde` + `toml`, `serde_json`, `regex`, `which`, `anyhow`, `tempfile`,
`chrono`. No async. Dev-dependencies `assert_cmd` and `predicates`, for the
tests that run the binary and read its output.

This entry writes the `Cargo.toml` the other four inherit, so the dependency
list is settled here: a later entry needing a crate nobody planned for is worth
raising rather than adding quietly.

**Verification:** `cargo test` and `cargo clippy -- -D warnings`. No disc, no
encode, no drive letter — this entry is fully provable by a factory run.

---

### Task 1: Skeleton, config, tools

**Files:** Create `Cargo.toml`, `config.example.toml`, `src/main.rs`,
`src/config.rs`, `src/tools.rs`, `tests/config.rs`.

**Interfaces:**
- Produces: `Config` (every key in [`../Configuration.md`](../Configuration.md),
  same names), `Config::load(dir: &Path) -> Result<Config>`,
  `Tools::resolve(&Config) -> Tools`, `Tools::missing(&self) -> Vec<MissingTool>`
  where `MissingTool { name: &'static str, config_key: &'static str }`.
- Consumes: nothing.

- [ ] **Step 1: Write the failing tests** in `tests/config.rs`:
  `defaults_apply_when_no_config_file`, `config_toml_overrides_one_key_only`,
  `unknown_keys_are_ignored`, `language_list_accepts_array_and_string`,
  `tool_from_config_wins_over_path`,
  `tool_falls_back_to_path_then_default_install_path`,
  `missing_tool_is_reported_with_its_config_key`. Plus one `assert_cmd` test,
  `doctor_names_each_tool_its_path_and_its_source`: run the binary with a
  `config.toml` naming one tool at a path that exists and one that does not,
  and assert the output names both tools, where each was looked for, and the
  config key that fixes the missing one. That is the test for **Review focus**
  #4 — the unit test above proves the data, this one proves a person reading
  the screen is told.
- [ ] **Step 2: Run `cargo test` — expect failure to compile (no `Config`).**
- [ ] **Step 3: Implement `Config`** — a serde struct with `#[serde(default)]`
  per field so a partial `config.toml` merges, defaults from a `Default` impl
  carrying the Windows paths from the parent plan's *What the port keeps as-is*
  table. `AudioLanguages` / `SubtitleLanguages` deserialize from either a
  sequence or a comma string into `Vec<String>`.
- [ ] **Step 4: Implement `Tools::resolve`** with the lookup order from the
  parent's **Global constraints**, and `dvdrip doctor`, which prints each tool,
  where it was found and from which source, or that it is missing and which
  config key sets it.
- [ ] **Step 5: Port `InstallTools.ps1` as `dvdrip install-tools`** — the same
  five winget ids, the same `--skip-*` flags, skipping anything already
  resolved, and the same seconv-needs-5.4.0-beta5 warning. Test the decision —
  which ids would be installed given a set of present tools — not winget itself.
- [ ] **Step 6: `cargo test` and `cargo clippy -- -D warnings` pass.**
- [ ] **Step 7: Commit.**

### Task 2: Naming rules

**Files:** Create `src/naming.rs`. Test in-module.

**Interfaces:**
- Consumes: `Config` (Task 1).
- Produces: `SeriesInfo { show: String, season: u32 }`,
  `series_info(dir_name: &str) -> Option<SeriesInfo>`,
  `EpisodeTag { first: u32, last: u32, tag: String }`,
  `episode_tag(base_name: &str) -> Option<EpisodeTag>`,
  `output_name(dir: &str, raw_base: &str, multiple: bool) -> String`.

- [ ] **Step 1: Write the failing tests** — the cases the current regexes in
  `Scripts/Config.ps1:47,62` and `ConvertNext.ps1:173` accept and reject:
  `The_Crown_S01` → show `The Crown`, season 1; `TheCrownS01` likewise; a plain
  movie folder → `None`; `E05` → single; `E01-E03` and `E01-03` → range with
  canonical tag `E01-E03`; `E03-E01` → `None`; `E05` in a season folder →
  `The Crown - S01E05.mkv`; same file in a movie folder with siblings →
  `<folder> - <base>.mkv`; alone → `<folder>.mkv`.
- [ ] **Step 2: Run the tests — expect failure.**
- [ ] **Step 3: Implement the three functions.**
- [ ] **Step 4: Tests pass.**
- [ ] **Step 5: Commit.**

### Task 3: mkv facts and the tool runner

**Files:** Create `src/mkv.rs`, `src/proc.rs`, `tests/fixtures/`, `tests/mkv.rs`.

**Interfaces:**
- Consumes: `Tools` (Task 1).
- Produces: `TitleFacts { duration: f64, chapters: usize, chapter_start: Vec<f64> }`,
  `facts_for(path, &Tools) -> Result<TitleFacts>`,
  `SubtitleTrack { id: u64, language: Option<String> }`,
  `subtitle_tracks(path, &Tools) -> Result<Vec<SubtitleTrack>>`,
  `run_logged(exe, args, log: &mut LogFile, label, Progress) -> Result<i32>`.

- [ ] **Step 1: Record fixtures** — `mkvmerge -J` output and
  `mkvextract … chapters -s` output for a 12-chapter film and a 3-episode Play
  All, committed under `tests/fixtures/`. Take the real output from `I:\Video`;
  do not hand-write it.
- [ ] **Step 2: Write the failing tests** — duration in ns parses to seconds;
  12 `CHAPTER01=…` lines give 12 ascending starts; a malformed chapter line is
  skipped, not fatal; `mkvmerge -J` with no subtitle track gives an empty vec,
  not an error; a track with no `language` gives `None` (the `und` fallback is
  the caller's job, in [`rust-convert-command.md`](rust-convert-command.md));
  **invalid UTF-8 in a tool's stdout is logged lossily** (feed the runner a
  fixture of cp1252 bytes).
- [ ] **Step 3: Run the tests — expect failure.**
- [ ] **Step 4: Implement `mkv.rs`** — serde structs over the `-J` shape, and a
  line parser for the chapter dump.
- [ ] **Step 5: Implement `proc.rs`** — spawn with piped stdout/stderr, read
  both to the log, `String::from_utf8_lossy` per line, return the exit code.
  With `Progress`, swallow HandBrake's `task N of M, P %` lines and show one
  in-place percentage at 5-point steps, as `ConvertNext.ps1:123-137` does.
- [ ] **Step 6: Tests pass.**
- [ ] **Step 7: Commit.**

### Review-focus tests this entry owns

From the parent's **Review focus** list:

- [ ] #1 non-UTF-8 tool output — Task 3 step 2, the cp1252 fixture.
- [ ] #2 paths with spaces and `ä`/`ö` — argv is passed as `OsStr` through
  `Command`, never a shell string. Add one test in Task 1 that
  `Tools::resolve` keeps a path containing a space intact.
- [ ] #4 a tool missing or installed elsewhere — Task 1 step 1,
  `missing_tool_is_reported_with_its_config_key`.

## Open questions for the human

Checked against the repo before writing this: the `Config.ps1:47,62` and
`ConvertNext.ps1:173` regex references match, `I:\Video` is present for the
fixtures, and the parent plan's task numbering (1-3 here, 4-5, 6, 7, 8 in the
other entries) matches [`rust-conversion.md`](rust-conversion.md).

1. **The Rust toolchain is not installed here.** `cargo` and `rustup` are not
   on `PATH`, so `cargo test` and `cargo clippy` cannot run on this machine.
   Install stable Rust here, or say where the checks run?
2. **`create_branch`.** Committed `Tasks.md` says `true`; the working copy says
   `false`. It decides whether this task gets `feature/rust-skeleton-and-config`
   when it reaches `in_progress`. The plan works either way.
3. **Fixtures.** Task 3 step 1 records real `mkvmerge -J` and chapter output
   from `I:\Video`. Name the two titles to record: a 12-chapter film and a
   3-episode Play All. Or I pick them.

### answers

2. no branch
3. pick, i will provide a short video later

## How to review

Run from the repo root in a new PowerShell, so `cargo` is on PATH.

1. `cargo test` → 32 tests pass across six test binaries: 8 naming unit tests,
   9 config, 1 doctor, 4 install, 6 mkv, 4 proc. Run.
2. `cargo clippy --all-targets -- -D warnings` exits 0, and `cargo fmt --check`
   exits 0. Run.
3. `target\debug\dvdrip.exe doctor --config-dir .` lists six tools. On this
   machine all six resolve from their default install paths and it exits 0. Run.
   A missing tool shows `MISSING`, the paths it was looked for at, and the config
   key that fixes it. This machine has every tool installed, so that case is
   checked by the unit test `doctor_report_names_a_missing_tool_with_its_path_and_config_key`
   and not by eye.
4. `target\debug\dvdrip.exe --help` lists `doctor` and `install-tools`. Run.
5. Config: copy `config.example.toml` to `config.toml`, change `MinLengthSeconds`,
   and `doctor` still runs. Not run by hand. `config_toml_overrides_one_key_only`
   covers it.
6. **Not run: `install-tools`.** It would install software through winget, so I
   did not run it. Its decision, which packages to install given what is present
   and the skip flags, is covered by `tests/install.rs`. Run it yourself with a
   `--skip-*` flag if you want to see winget's part.
7. **Fixtures.** `tests/fixtures/kiki-mkvmerge.json` and `kiki-chapters.txt` are
   real output for `I:\Video\Ghibli\KikisDeliveryService.mkv`: 12 chapters,
   5928 s, two `fin` subtitle tracks (VobSub and SRT). **Missing: the
   3-episode Play All.** No title in `I:\Video` is one. Every title over 4000 s
   is a film or a single episode, so I did not record one. Your short video, when
   you send it, may be the source.
8. Decisions to check:
   * `src/lib.rs` is added, so the tests can call the logic. The plan listed
     only `main.rs`.
   * `Cargo.toml` is edition 2021, as the plan says. `chrono` is dropped, since
     nothing uses it yet.
   * `.gitignore` gains `target/` and `config.toml`.
   * Tool paths in `Config` are `Option`. "Not set in config" is then distinct
     from "set to the default", and the defaults live in `tools.rs`.
   * No branch, as you answered. The `branch:` key is removed from this task file.
   * The code is one commit, `58e1da3`, not one per task.
9. **Not run:** `facts_for` and `subtitle_tracks` run mkvmerge and mkvextract
   against a real file. They are checked only through the parsers that read their
   output.
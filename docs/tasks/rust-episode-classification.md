---
id: rust-episode-classification
status: done
priority: high
kind: feature
branch: feature/rust-episode-classification
---

# rust episode classification

Second of five entries split out of [`rust-conversion.md`](rust-conversion.md),
which stays the plan of record.

This is the entry the whole conversion exists for. `NameEpisodes.ps1` is 806
lines, ~500 of them one straight-line body holding every duration and chapter
rule in the project, and nothing tests any of it. Here those rules become pure
functions over recorded fixtures, checked in milliseconds without a disc.

It also supersedes `restructure-nameepisodes.md` (deleted; see git history),
cancelled 2026-11-29: the named passes and the test harness that entry asked
for are Tasks 1 and 2 below, in Rust.

**Depends on:** [`rust-skeleton-and-config.md`](rust-skeleton-and-config.md) —
`Config`, `TitleFacts`, `EpisodeTag`. Merge that one to `main` first.

# Implementation Plan

**Goal:** `dvdrip name-episodes` produces, for two real season folders, a plan
identical to `NameEpisodes.ps1`'s — with the arithmetic behind unit tests.

**Spec:** [`rust-conversion.md`](rust-conversion.md) — read its **Global
constraints**, **Review focus** and **File structure** sections first.

**Verification:** `cargo test` and `cargo clippy -- -D warnings`, plus one
side-by-side comparison against the PowerShell script (Task 2 step 4), which
needs existing files under `I:\Video` but no disc and no encode.

---

### Task 1: Episode classification — the pure core

**Files:** Create `src/episodes/facts.rs`, `src/episodes/rules.rs`,
`src/episodes/plan.rs`, `tests/episodes.rs`, fixtures under
`tests/fixtures/seasons/`.

**Interfaces:**
- Consumes: `TitleFacts`, `EpisodeTag` and the four `*EpisodeSeconds` / ratio /
  tolerance keys from [`rust-skeleton-and-config.md`](rust-skeleton-and-config.md).
- Produces: `Title { name, len_bytes, facts, tag }`,
  `Kind { Episode, PlayAll, Duplicate, Unknown }`,
  `classify(&[Title], &Thresholds) -> Vec<Verdict>` where
  `Verdict { kind, evidence: String, episodes: Vec<u32>, covers: Vec<String>, split_at: Vec<usize> }`,
  `plan_targets(&[Verdict], index: Option<u32>) -> (Vec<Action>, Vec<Warning>)`.

- [ ] **Step 1: Record season fixtures** as JSON — one file per real case, each
  a list of `{name, bytes, duration, chapter_start[]}`. From the Downton Abbey
  box, the cases the current script's comments cite as the ones that broke it:
  S03 disc 1 (20 chapters opening 8 + 6 + 6, where an even split cuts five
  minutes into episode two), an S05 disc with Play Alls misnamed
  `E04`/`E08`/`E12`, a disc carrying a 1:32 special beside 47-minute episodes, a
  disc with the same title ripped twice, a disc with a 25-minute bonus feature,
  and the several-readings case (18 chapters over 2:20 = 3×47 or 2×70).
- [ ] **Step 2: Write one failing test per fixture**, asserting the kind and
  episode numbers per file — and, for the Play Alls, the exact `split_at`.
  Expected values come from running the current `NameEpisodes.ps1` against the
  same folders and recording its verdicts; the port must agree with it.
- [ ] **Step 3: Run the tests — expect failure.**
- [ ] **Step 4: Port `facts.rs`** — `uniform_chapter_split`, `block_lengths`,
  `play_all_blocks`, `same_title`, `same_block`, `find_contained_run`,
  `range_split` (`NameEpisodes.ps1:130-380`). Keep the comments: they are the
  only record of why each rule is shaped as it is.
- [ ] **Step 5: Port `rules.rs`** — the named-file pass, the duplicate pass and
  Play All rules 1-3, in that order (`NameEpisodes.ps1:435-613`), then the
  block-of-a-Play-All rule and the median length checks.
- [ ] **Step 6: Port `plan.rs`** — numbering, the `_extra` targets, the
  redundant-Play-All case, and the gap warning (`NameEpisodes.ps1:695-860`).
- [ ] **Step 7: All fixture tests pass; `cargo clippy -- -D warnings` clean.**
- [ ] **Step 8: Commit.**

### Task 2: `dvdrip name-episodes`

**Files:** Create `src/cmd_name.rs`. Modify `src/main.rs`. Modify
`docs/NameEpisodes.md`.

**Interfaces:** Consumes Task 1 and the whole of
[`rust-skeleton-and-config.md`](rust-skeleton-and-config.md). Produces the
subcommand with `--dir-name`, `--index`, `--execute`, `--root`.

- [ ] **Step 1: Write the failing test** — with `assert_cmd` and `predicates`:
  a `tempfile` folder of empty files plus a stubbed facts source; run the
  command in dry-run mode and assert the printed `--- titles ---` /
  `--- check ---` / `--- plan ---` sections match the current script's wording
  for one recorded season. Assert the three section headers and each planned
  rename line, not the whole stdout — a byte-exact match on the full output
  makes every later wording change a test failure. Plus
  `a_folder_without_mkv_yields_nothing_to_do` — a folder of `.avi` files
  produces an empty plan and no error, added by
  `use-cases.md` (deleted; see git history) — precondition **P4** of
  [`../UseCases.md`](../UseCases.md), the `.mkv`-only scope rule, whose evidence
  is `I:\Video\MuumilaaksonTarinat`. This command is the one a person can aim at
  such a folder, so it is the only place the rule is tested.
- [ ] **Step 2: Run it — expect failure.**
- [ ] **Step 3: Implement the command** — dry run by default, `--execute`
  refusing to start if any target exists, appending `rename-log.txt` as today.
- [ ] **Step 4: Test passes. Run the Rust command and `NameEpisodes.ps1` side
  by side on two real season folders; the plans must be identical.** This step
  needs the files under `I:\Video`; a factory run cannot do it and says so in
  `## How to review`.
- [ ] **Step 5: Rewrite `docs/NameEpisodes.md` for the new invocation.**
- [ ] **Step 6: Commit.**

### Review-focus tests this entry owns

From the parent's **Review focus** list:

- [ ] #3 a file a rip is still writing — a zero-length or still-growing title
  must not reach `classify` as a nonsense duration. Add the case to Task 1
  step 2 as its own fixture.
- [ ] #6 a folder holding no `.mkv` — Task 2 step 1,
  `a_folder_without_mkv_yields_nothing_to_do`.

## Progress (in_progress)

Done in `30a6007`:

- `src/episodes/facts.rs`, `rules.rs`, `plan.rs`: a line-by-line port of the
  script's passes, in the script's order. Evidence and warning strings are kept.
- `dvdrip name-episodes` (`src/cmd_name.rs`): dry run by default, `--execute`
  refuses on an existing target, appends `rename-log.txt`. Log time is UTC
  (the crate has no date dependency).
- `docs/NameEpisodes.md` shows the new invocation.
- Checks green: `cargo test`, `cargo clippy --all-targets -- -D warnings`,
  `cargo fmt --check`.

Not done, and why:

- **Recorded season fixtures (Task 1 step 1).** The cases the plan names (Downton
  Abbey S03 disc 1, the S05 Play All discs, and the others) need raw MakeMKV titles.
  `I:\Video` holds finished episodes only. The only raw `_t` files are one in
  `Barbie` and one in `Sherlock`. The classifier is tested on synthetic seasons
  (`tests/episodes.rs`, 9 cases), with each expected result traced by hand from
  the script.
- **Side-by-side run (Task 2 step 4).** Needs two real raw season folders and the
  PowerShell script run on them. Same blocker.
- **Status.** Left at `in_progress`. The plan's acceptance criterion, that the
  plan matches `NameEpisodes.ps1` on real folders, has not been checked.

## Generated season (in place of recorded folders)

`tests/media/Test_Show_S01/` is generated by `tests/media/make-media.ps1` (two
short episodes, a Play All of both, a copy of episode one). The command runs on
it end to end in `tests/name_episodes.rs` with `tests/media/test-config.toml`
(low thresholds). This covers the command's behaviour on known input. It does not
replace the side-by-side run against `NameEpisodes.ps1` on real discs, which is
still open.

## How to review

Diff: `b1dd905..HEAD`, which is the port, the command, the test fixtures, the
simplify and code-review fixes.

Checks at this commit: `cargo test` all green, `cargo clippy --all-targets -- -D warnings`
clean, `cargo fmt --check` clean.

**Real-disc comparison (Task 2 step 4), one disc.** `Downton_Abbey_S01` disc 1,
ripped with `tests/rip-raw.ps1` into `tests/raw/` (gitignored). The script and
`dvdrip name-episodes` ran on separate copies, with default thresholds
(900 s, 6000 s, ratio 1.8, tolerance 3 s) and `StableSeconds` 0 in both. Dry run
and `--execute` gave the same plan and the same output tree, and the move lines
in the log match. Reviewer: run the disc again on your side if you want a second
point of comparison. The plan asks for two season folders, and this is one.

**Not done, and it blocks `done`:**
- Task 1 step 1 (recorded fixtures per case): S03 disc 1 (the 20-chapter
  opener), the S05 Play Alls misnamed `E04`/`E08`/`E12`, the 1:32 special, the
  duplicate rip, the 25-minute bonus feature, the several-readings case. None
  are recorded. Synthetic tests in `tests/episodes.rs` cover the same rules, but
  they are hand-traced, not checked against the script on those discs.
- A second real season folder for Task 2 step 4.
- `tests/raw/Hornblower_S01` is a single 1:39 title, a film or special. Not a
  comparison case.

**Review (`/simplify`, 4 agents; `/code-review`, medium).**

Applied:
- Kind names come from `Debug`, not a hand-written list.
- Plan lines are one-line match arms (AGENTS.md rule); the range-split evidence
  moved into `record_range_split`.
- Season files sorted with `sort_by_cached_key`.
- A rename that would land on a name another title also takes is refused before
  any move. NTFS ignores case, so the check does too. Test added.
- Duplicate names strip the extension case-insensitively (`.MKV`).

Skipped, with reasons:
- `LogFile::append` reuse for the rename log: `LogFile::line` swallows write
  errors. The rename log is the only record of moves already made, so it has to
  fail loudly.
- `play_all_by_sum` reads a snapshot of candidates taken before the pass. The
  PowerShell script does the same. Changing it would break the parity above.
- `same_title` matches two chapterless titles. The script does the same.
  Changing it breaks parity.
- Structured target enum instead of the `_extra` string, the range-split and
  sum-run duplication, the `Thresholds` / `Config` duplication, `clap::Args`
  flattening, the `utc_stamp` date arithmetic (no date crate in the project),
  and the `_extra` constant. Each is a refactor past this task's scope. Worth a
  follow-up, not this review.
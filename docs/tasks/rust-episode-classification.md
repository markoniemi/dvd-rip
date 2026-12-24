---
id: rust-episode-classification
status: draft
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

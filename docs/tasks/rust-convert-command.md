---
id: rust-convert-command
status: in_review
priority: medium
kind: feature
branch: feature/rust-convert-command
---

# rust convert command

Third of five entries split out of [`rust-conversion.md`](rust-conversion.md),
which stays the plan of record. Ports `ConvertNext.ps1` — the encode, the OCR
pass and the remux — as `dvdrip convert`.

**Behaviour is ported, not improved.** Two known bugs stay their own entries,
after this one: the auto-crop difference
([`auto-crop-differs-per-file.md`](auto-crop-differs-per-file.md), answer 4) and
seconv's silent failure
(`seconv-failure-is-silent.md` (deleted; see git history), the second
answer 4). So HandBrake's argv is ported character for character, crop option
and all, and a dropped OCR track keeps failing quietly here.

**Depends on:** [`rust-skeleton-and-config.md`](rust-skeleton-and-config.md) —
`Config`, `Tools`, `run_logged`, `subtitle_tracks`, `output_name`. Merge that
one to `main` first. Independent of
[`rust-episode-classification.md`](rust-episode-classification.md).

# Implementation Plan

**Goal:** `dvdrip convert` does what `ConvertNext.ps1` does, with the pure
decisions — which file to pick up, which tracks to OCR, what argv to build —
under unit test.

**Spec:** [`rust-conversion.md`](rust-conversion.md) — read its **Global
constraints**, **Review focus** and **File structure** sections first.

**Verification:** `cargo test` and `cargo clippy -- -D warnings` prove the
decisions. **Proving it converts needs a human at this machine** (Task 1
step 5): a factory run can implement this entry and reach `in_review`, but
cannot tell you the output is right.

---

### Task 1: `dvdrip convert`

**Files:** Create `src/cmd_convert.rs`. Modify `src/main.rs`,
`docs/ConvertNext.md`.

**Interfaces:** Consumes the whole of
[`rust-skeleton-and-config.md`](rust-skeleton-and-config.md). Produces the
subcommand with `--watch`, `--poll-seconds`, `--skip-subtitles`,
`--replace-bitmap-subs`, `--only`, `--show-tool-output`.

- [ ] **Step 1: Write the failing tests** over the pure parts, no encode: the
  `.converted` marker and `StableSeconds` skip decide what a pass picks up; OCR
  track selection keeps only `SubtitleLanguages`, mapping absent/`und` to
  `DefaultOcrLanguage` (`ConvertNext.ps1:205-210`); seconv's `--track-number` is
  `mkvmerge` id + 1; the mkvmerge remux argv for two same-language SRTs names
  the smaller one `(OCR, forced)` with the forced flags
  (`ConvertNext.ps1:285-297`); a missing `.traineddata` yields a skip **and** a
  reported failure. Three more, added by
  `use-cases.md` (deleted; see git history) after mapping the cases onto this entry:
  `only_picks_exactly_that_file` — `--only` converts that file and writes no
  marker for any other (UC-10, the flag was ported with nothing asserting it);
  `sparse_srt_is_kept_not_reported_as_failure` — a track that OCRs to two cues
  is a success, not a failure (UC-13, the forced-caption disc: the failure mode
  to catch is the opposite one).
- [ ] **Step 2: Run them — expect failure.**
- [ ] **Step 3: Implement the pass** — scan, encode, OCR per track, remux,
  marker, per-file log beside the raw file, same console lines. HandBrake's
  argv, verbatim from `ConvertNext.ps1`:

  ```
  -i <raw> -o <out> --verbose=0 -e x265 -q 22
  --audio-lang-list fin,eng,jpn --all-audio --aencoder copy
  --subtitle-lang-list fin,eng --all-subtitles
  ```

  with the language lists joined from the config arrays. No crop option — that
  is [`auto-crop-differs-per-file.md`](auto-crop-differs-per-file.md)'s to fix.
- [ ] **Step 4: Tests pass.**
- [ ] **Step 5: Convert one real raw file end to end and compare the output's
  track list against the PowerShell version's.** Human only — name it as such
  in `## How to review`.
- [ ] **Step 6: Rewrite `docs/ConvertNext.md`.**
- [ ] **Step 7: Commit.**

### Review-focus tests this entry owns

From the parent's **Review focus** list:

- [ ] #3 a file a rip is still writing — Task 1 step 1, the `StableSeconds`
  skip.
- [ ] #5 a track tagged `und` or missing a `.traineddata` — Task 1 step 1, both
  halves: the `und` → `DefaultOcrLanguage` fallback, and the missing-traineddata
  case reported rather than swallowed.
- [ ] #7 a subtitle track that OCRs to very few cues — Task 1 step 1,
  `sparse_srt_is_kept_not_reported_as_failure`.

## Open questions for plan review

Answer these before the status moves to `planned`. The plan above does not
decide them.

1. **Which raw file does Step 5 convert?** It needs a human at this machine.
   Candidates already on disk, gitignored under `tests/raw/rip/`:
   `Downton_Abbey_S01/title_t01.mkv` (1:05:37, the first episode-length title)
   or `Downton_Abbey_S01/title_t02.mkv` (0:47:31). `Hornblower_S01` is a film,
   which does not exercise the episode path. Pick one, or say if you want a
   different disc.
2. **Drop the stale `branch:` key?** `create_branch` is off in `Tasks.md`, so
   the task has no branch and the protocol leaves `branch:` out. The key
   `feature/rust-convert-command` is there now. OK to remove it?

## How to review

Checks, repo root, all green:

- `cargo test`: all pass, 11 of them in `tests/convert.rs`.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.

Review run on the diff: `/simplify` and `/code-review` (medium).

Applied from `/simplify`:

- Track naming collapsed into one helper (`name_one`/`named`).
- OCR match arms moved to `report_lost` and `kept_srt` helpers.
- `Options` derives `clap::Args` and is flattened into the `Convert` subcommand, so the match arm is one line.
- The tessdata listing runs once per run, not once per raw file.
- The marker check and file age run cheapest first.
- `sorted_entries` replaces two copies of the read-dir-sort code. `first_srt` uses `min`.
- A duplicate comment in `proc.rs` is gone.

Skipped from `/simplify`, with reasons:

- Reusing `cmd_name::file_name`: it returns empty for non-UTF-8 names, convert's helper is lossy. Sharing it would change `name-episodes`.
- Reusing `cmd_name::season_files`: it sorts by disc title order, convert sorts by name. Sharing it would change the processing order.
- Tesseract location rule: `Tools` already owns it. Left duplicated; follow-up.
- Passing PATH to seconv via `Command::env`: `proc` has no env option, and adding one touches every spawn. The global `set_var` stays for now; follow-up.
- Store the Matroska track number once: left, the `+ 1` sites are covered by the seconv test. Follow-up.
- Scratch-directory guard: left as is.

Applied from `/code-review`:

- An error in the OCR step no longer aborts the pass. It is reported, counted as a lost track and the marker is still written. Before, the next run found the encoded output, marked the file done and never OCR'd it.
- `is_pending` gets the real marker state in production, so the tested rule is the rule that runs.

Skipped from `/code-review`, as behaviour the PowerShell original has too (global constraint: behaviour ported, not improved):

- HandBrake writes straight to the final name, so an interrupted encode is accepted by a later run. Follow-up if wanted.
- An existing output with the same name is accepted without checking it belongs to this raw.
- Watch repeats the "still being written" line each poll.
- A failed encode still exits 0.

Not verified here, needs a human:

- **Step 5, real-file comparison: done, 2026-12-31.** Input `tests/raw/rip/Downton_Abbey_S01/title_t01.mkv`, copied to `I:\dvdrip-step5\rust\` and `I:\dvdrip-step5\ps\` (not `I:\Video`). Both sides ran with the same settings. `Scripts/ConvertNext.ps1` ran from a scratch copy with only `VideoRoot` changed.
  - Track lists match (`mkvmerge -J`): HEVC video `und`; two AC-3 `eng` audio tracks; six subtitle tracks with the same ids, languages, names and flags: `fin` (id 3), `fin` (id 4), `eng` forced and default (id 5), `eng (OCR)` (id 6), `fin (OCR, track 7)` (id 7), `fin (OCR)` (id 8).
  - Output files are the same size (453,317,577 bytes) but their SHA256 hashes differ. Cause not checked.
  - Encode time: PowerShell 18m58s. Rust not timed.
  - Log size: Rust `.log` about 418 KB, PowerShell about 24 KB. Not checked why.
- The missing-tool error text is not exercised: all six tools resolve on this machine.
- The full encode was run on the copy; the real library was not converted.

Open question from the plan, still unanswered: whether to drop the stale `branch:` key.
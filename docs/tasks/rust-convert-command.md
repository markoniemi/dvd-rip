---
id: rust-convert-command
status: draft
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

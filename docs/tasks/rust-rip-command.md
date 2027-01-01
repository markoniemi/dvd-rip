---
id: rust-rip-command
status: done
priority: medium
kind: feature
---

# rust rip command

Fourth of five entries split out of [`rust-conversion.md`](rust-conversion.md),
which stays the plan of record. Ports `RipDisc.ps1` as `dvdrip rip`: the
MakeMKV title scan, `titles.txt`, the `_rip` staging folder and the move-up.

**Depends on:** [`rust-skeleton-and-config.md`](rust-skeleton-and-config.md) —
`Config`, `Tools`, `run_logged`, `series_info`. Merge that one to `main` first.
Independent of the other three.

# Implementation Plan

**Goal:** `dvdrip rip` does what `RipDisc.ps1` does, with the MakeMKV robot-mode
parse and the staging rules under unit test against a recorded fixture.

**Spec:** [`rust-conversion.md`](rust-conversion.md) — read its **Global
constraints**, **Review focus** and **File structure** sections first.

**Verification:** `cargo test` and `cargo clippy -- -D warnings` prove the parse
and the file moves. **Ripping a real disc is the human's check** — a factory run
has no drive `J:` and no disc in it.

---

### Task 1: `dvdrip rip`

**Files:** Create `src/cmd_rip.rs`. Modify `src/main.rs`, `docs/RipDisc.md`.

**Interfaces:** Consumes `Config`, `Tools`, `run_logged` and `series_info` from
[`rust-skeleton-and-config.md`](rust-skeleton-and-config.md). Produces the
subcommand with `--title`, `--index` and `--drive`.

- [ ] **Step 1: Write the failing tests** against a recorded
  `makemkvcon -r info disc:0` fixture: `DRV:0,…` yields the disc label; `TINFO`
  lines yield one row per title in title-id order with chapters, duration and
  source; `1:10:27` and `3:41` both parse; a duration that parses to nothing is
  `Rip = "?"`; `--minlength` decides `yes`/`no` (`RipDisc.ps1:67-98`). Then the
  staging rules: a name already taken becomes `C1_d2_t00.mkv`, counter before
  `_tNN` (`RipDisc.ps1:107-128`); renaming stops rather than scattering when the
  target exists (`RipDisc.ps1:133-155`).
- [ ] **Step 2: Run them — expect failure.**
- [ ] **Step 3: Implement the command** — label detection, `titles.txt` append,
  `_rip` staging folder, move up, optional `--index` renames. Keep
  `makemkvcon64.exe` and the `J:` default as they are.
- [ ] **Step 4: Tests pass.** Ripping a real disc is the human's check — name it
  as such in `## How to review`.
- [ ] **Step 5: Rewrite `docs/RipDisc.md`.**
- [ ] **Step 6: Commit.**

### Review-focus tests this entry owns

From the parent's **Review focus** list:

- [ ] #2 paths holding spaces and Scandinavian characters — a disc label with
  `ä`/`ö` and one with a space must come out of the fixture parse intact and
  reach `titles.txt` unchanged. Add both to Task 1 step 1.

## Open questions for plan review

Answer these before the status moves to `planned`. The plan above does not decide
them.

1. **Fixture for the MakeMKV parse.** Step 1 needs a recorded
   `makemkvcon -r info disc:0` output. The repo has `tests/fixtures/makemkv-no-drive.txt`
   (no disc) and a stub script, but no disc title table. Options: commit a copy of
   `tests/raw/rip/Downton_Abbey_S01/info.txt` (a real disc's title table from the
   gitignored raw folder; it would need checking for anything personal), or write a
   synthetic one. Which?
2. **Disc labels with `ä`/`ö` and a space.** Review-focus item #2 needs both in the
   fixture. No disc on hand has `ä` or `ö` in its label. Use a synthetic fixture for
   this, or wait for a real disc?
3. **Stale `branch:` key.** `create_branch` is off, so this task has no branch and
   `feature/rust-rip-command` should not be there. Same question as the convert task.
   OK to remove it?

Checked against the code: the `RipDisc.ps1` lines the plan cites (67, 98, 107, 128,
133, 155) exist. `series_info`, `run_logged` and `Tools` are in place, and
`rust-skeleton-and-config` is `done`. The cited ranges were not read in full.

### answers

1. copy
2. synthetic
3. remove

## How to review

Checks, run on `main` after commit `9545e35`:

- `cargo test`: every binary passes. `cargo test --test rip_parse` passes 20/20.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- `Scripts/Test-Docs.ps1`: all good (`docs/RipDisc.md` rewritten for `dvdrip rip`).
- `dvdrip rip --help` prints the three flags that `docs/RipDisc.md` describes.

Review done: `/simplify` (commit `aa24dec`) and `/code-review` medium (fixes in
`9545e35`). Fixed: `--index` episode order follows title number, so a disc counter
(`C1_d2_t01`) no longer sorts ahead of `C1_t00`; folder names that clean to empty,
`.` or `..` fall back to the label; a stamped sibling folder that already existed
is no longer reported as created, so a blank rip cannot delete it.

Skipped, with reasons:

- `--drive` only changes the console line, since MakeMKV always reads `disc:0`.
  The plan asks for the flag, so it stays. A later change should print `disc:0`.
- Reading the info dump back from a temp file: needs a capture-to-string variant
  in `proc.rs`. Follow-up.
- `mkv_names` via `cmd_name::season_files` and the `_tNN` regex shared with
  `cmd_name`: different sort order, and would change rename order. Follow-up.
- `cmd_convert.rs` and `tools.rs` changed for `Tools::require`: outside this
  task's named files, but the change is the shared helper convert already used.

Not ported, recorded in `docs/RipDisc.md`: the cell-trim warnings and the duration
cross-check. Until they are, `Scripts/RipDisc.ps1` is the script to use where
truncation must be caught.

Human check, not run here (no drive `J:`, no disc in the factory): rip a real disc
with `dvdrip rip --title <name>`, then compare `titles.txt` and the file names
against `RipDisc.ps1` on the same disc. The fixture was copied from a real
`info.txt` (`tests/raw/rip/Downton_Abbey_S01`); it holds the drive model string and
disc label `G7_56761D1`, which is why it is in `tests/fixtures/`.
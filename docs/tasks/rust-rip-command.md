---
id: rust-rip-command
status: draft
priority: medium
kind: feature
branch: feature/rust-rip-command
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

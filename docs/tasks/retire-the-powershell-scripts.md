---
id: retire-the-powershell-scripts
status: draft
priority: low
kind: task
branch: task/retire-the-powershell-scripts
---

# retire the powershell scripts

Last of five entries split out of [`rust-conversion.md`](rust-conversion.md),
which stays the plan of record. Deletes `Scripts/` and rewrites the docs around
`dvdrip`.

**Depends on all four others**, and must land last: it removes the fallback. Do
not start it before `rip` and `convert` have been run for real against a disc,
because after it there is no PowerShell left to compare against.

# Implementation Plan

**Goal:** `Scripts/` is gone, `README.md` and `docs/` describe `dvdrip`, and a
test keeps the links honest.

**Spec:** [`rust-conversion.md`](rust-conversion.md).

**Verification:** `cargo test` — including the new `tests/docs.rs`. No disc, no
encode; fully provable by a factory run, once the other four have landed.

---

### Task 1: Retire the PowerShell scripts

**Files:** Delete `Scripts/` entirely — the five `.ps1` files,
`Scripts/Config.ps1`, `Scripts/config.example.json` and
`Scripts/Test-Docs.ps1` (answer 6). Modify `README.md`,
`docs/Configuration.md`, `docs/InstallTools.md`. Create `tests/docs.rs`.

- [ ] **Step 1: Write the failing test** — `tests/docs.rs`: every relative link
  in `README.md` and `docs/*.md` resolves to a file that exists, and every
  subcommand `dvdrip` exposes has a `docs/*.md` naming it. That is what
  `Test-Docs.ps1` checked, minus the comment-based-help part `clap` now makes
  structural.
- [ ] **Step 2: Run it — expect failure on the stale links.**
- [ ] **Step 3: Rewrite `README.md`** — `cargo build --release`, the five
  subcommands, the typical session, and the note about lowering
  `MinLengthSeconds` for TV.
- [ ] **Step 4: Rewrite `docs/Configuration.md`** for TOML: the same key table,
  the new file name and location, the tool-lookup order, the language arrays,
  and the JSON-to-TOML conversion shown side by side for the existing
  `config.json`.
- [ ] **Step 5: Rewrite `docs/InstallTools.md`** around `dvdrip install-tools`
  and `dvdrip doctor`, keeping the winget ids and the Subtitle Edit version
  trap.
- [ ] **Step 6: Delete `Scripts/`. `cargo test` passes; the docs test passes.**
- [ ] **Step 7: Commit.**

### Two files in `Scripts/` that are not code

`Scripts/` holds two files the delete would take with it:

- `config.json` — the **live config on this machine**, untracked. It is the
  input to the JSON-to-TOML conversion in step 4, so it has to be converted to
  `config.toml` and verified with `dvdrip doctor` **before** the folder goes.
  Step 6 does not run until that is done.
- `tmdb_api_key.txt` — left over from the removed poster feature, covered by
  `.gitignore`. Check with a human before removing it, and do not read or print
  its contents.

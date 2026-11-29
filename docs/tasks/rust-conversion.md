---
id: rust-conversion
status: cancelled
priority: high
kind: feature
branch: feature/rust-conversion
---

# rust conversion

- current scripts are win specific, might as well create rust implementation. create a plan for conversion.
- can this be implemented with dark-factory-plugin?

> **Split on 2026-11-29, and `cancelled` the same day — do not implement this
> entry.** The eight tasks it carried moved into five entries of their own,
> listed under **The five entries**. This file lives on as the shared spec they
> all point at: the constraints, the review focus and the file structure are
> here and are not repeated in them. `cancelled` here means *superseded*, not
> abandoned — the work is happening in those five.
>
> Nothing was ever implemented under this entry. `feature/rust-conversion` was
> named in the frontmatter but never created, and the only commits it produced
> are this file and its revisions on `main` (`e890cbd`, `7556bb8`, `f433ae9`).
> Nothing to revert.

# Implementation Plan

Revised 2026-11-29 after the answers at the end of this file. **Windows only**
was answer 1, so this is no longer a portability project — see *Why Rust, then*.

**Goal:** Replace the five PowerShell scripts with one Windows binary,
`dvdrip`, whose decision logic is unit-tested without a disc in the drive.

**Architecture:** One binary, five subcommands mirroring today's scripts
(`rip`, `convert`, `name-episodes`, `install-tools`, `doctor`). Every rule that
today lives inside a script body becomes a pure function over plain data —
durations, chapter marks, track lists — so it can be tested from recorded
fixtures. The external tools stay exactly as they are: MakeMKV, HandBrakeCLI,
mkvmerge, mkvextract, seconv. Rust replaces the glue, not the tools.

**Tech stack:** Rust, edition 2021, stable toolchain, no MSRV pin (answer 7).
`clap` (derive) for the CLI and `--help`, `serde` + `toml` for `config.toml`,
`serde_json` for `mkvmerge -J`, `regex`, `which` for `PATH` lookup, `anyhow`
for errors, `tempfile` for the OCR scratch dir, `chrono` for log timestamps. No
async, no extra runtime.

Dev-dependencies: `assert_cmd` and `predicates`, for the tests that run
`dvdrip` as a process and assert on what it printed — `doctor`'s report and
`name-episodes`' dry run. Everything else is tested as a function call, through
the plain `cargo test` harness, with no extra crate.

**Spec:** this task file. The behaviour being ported is specified by
[`../ConvertNext.md`](../ConvertNext.md), [`../RipDisc.md`](../RipDisc.md),
[`../NameEpisodes.md`](../NameEpisodes.md),
[`../InstallTools.md`](../InstallTools.md),
[`../Configuration.md`](../Configuration.md) and the scripts themselves.

## Why Rust, then

Windows-only takes portability off the table, so the conversion has to pay for
itself another way. It does, in four places:

- **The arithmetic gets tested.** `NameEpisodes.ps1` is 806 lines, ~500 of them
  one straight-line body, holding every duration and chapter rule in the
  project, and nothing tests any of it. In Rust those rules are pure functions
  over recorded fixtures, so a season folder's verdicts can be checked in
  milliseconds without a disc. This is the whole reason the task is `high`.
- **The PowerShell tax disappears.** `ConvertNext.ps1:115-121` exists only
  because PowerShell 5.1 wraps a native command's stderr in `ErrorRecord`s and
  sets `$?` to false on a clean exit. A `Command` with two pipes has no such
  problem.
- **One help system.** `clap` derives `--help` from the same struct that parses
  the flags, which is what `Test-Docs.ps1` checks by hand today.
- **One artifact.** `cargo build --release` gives one `dvdrip.exe` instead of
  five scripts that dot-source a sixth.

What it does **not** buy: speed (every minute is HandBrake's), fewer
dependencies (the five tools are unchanged), or portability (answers 1 and 2).

## What the port keeps as-is

Audited 2026-11-29. Windows-only means none of this has to be abstracted:

| Thing | Where | In the port |
|---|---|---|
| `C:\Program Files\…` tool paths | each script's `Get-RipConfig` defaults | Same paths, as the fallback in `Tools::resolve` |
| `DriveLetter = "J:"` | `RipDisc.ps1:48` | Same, a `--drive` flag over the config key |
| `VideoRoot = "I:\Video"` | all | Same default |
| `makemkvcon64.exe` | `RipDisc.ps1:50` | Same |
| winget install | `InstallTools.ps1` | Ported, as `dvdrip install-tools` |
| PowerShell stderr `ErrorRecord` hack | `ConvertNext.ps1:115-121` | Deleted — two clean pipes |
| Comment-based help + `Test-Docs.ps1` | all | Replaced by `clap` `--help` and a links test |
| `$env:TEMP`, `PATH` munging for Tesseract | `ConvertNext.ps1:79-82` | `std::env::temp_dir`, and `PATH` on the child's env |
| The arithmetic in `NameEpisodes.ps1` | 806 lines | Ported behind fixtures |

## Global constraints

- **Config moves to TOML** (answer 5): `config.toml` at the repo root,
  `config.example.toml` beside it, `Scripts/config.json` retired. The **key
  names stay exactly** as [`../Configuration.md`](../Configuration.md) lists
  them (`VideoRoot`, `MinLengthSeconds`, …) so that table stays true and the
  migration is syntactic, not semantic. Unknown keys stay silently ignored.
- One deliberate schema change TOML allows: `AudioLanguages` and
  `SubtitleLanguages` become arrays (`["fin", "eng"]`) and are joined with
  commas when building HandBrake's argv. A plain string stays accepted.
- No automatic migration. One machine, one 15-line file:
  [`retire-the-powershell-scripts.md`](retire-the-powershell-scripts.md) shows
  the JSON-to-TOML conversion by hand.
- Tool lookup order, everywhere: `config.toml` value → `PATH` → the default
  install path from the table above. First hit wins; nothing else is searched.
- **Behaviour is ported, not improved.** Two known bugs stay their own entries,
  after the port: [`auto-crop-differs-per-file.md`](auto-crop-differs-per-file.md)
  and [`seconv-failure-is-silent.md`](seconv-failure-is-silent.md) (answer 4,
  both halves). The port introduces **no** deliberate behaviour change.
- No step may need a disc in the drive or a 70-minute encode to pass. Anything
  that does is a human's check, named as such in `## How to review`.
- Tool output is **not** guaranteed UTF-8 — seconv's box-drawing banner comes
  out cp1252, as the mojibake in `L1_t00.mkv.log` shows. Decode lossily; never
  panic on a tool's bytes.

## Review focus

Five things the scripts handle and a rewrite can quietly lose. Each entry names
the ones it owns and carries their tests:

1. Non-UTF-8 bytes from a tool's stdout/stderr — must land in the log, lossily, not panic. (UC-12)
2. Paths holding spaces and Scandinavian characters (`Kikis_Delivery_Service`, `ä`/`ö`) — passed as argv, never through a shell. (UC-01)
3. A file a rip is still writing (`StableSeconds`) — skipped, not classified as a zero-length nonsense title. (UC-11)
4. A tool missing, or installed somewhere else — one clear message naming the config key to set, not a panic or a silent skip. (UC-16)
5. A subtitle track tagged `und` or missing a `.traineddata` — falls back to `DefaultOcrLanguage`, and the missing-traineddata case is reported rather than swallowed. (UC-12)
6. A folder holding no `.mkv` — nothing to do, no error. Only `.mkv` is in scope. (precondition P4; owned by `name-episodes` alone, the one command a person can aim at such a folder)
7. A subtitle track that OCRs to very few cues — a success, not a failure: a forced-caption disc holds two images per language. (UC-13)

Items 6 and 7 were added by [`use-cases.md`](use-cases.md), which mapped all 17
use cases onto these entries' tests; the numbering of 1-5 is fixed because the
five entries cite it. The use cases, not this list, are now the statement of
what the software is for: [`../UseCases.md`](../UseCases.md).

## File structure

```
Cargo.toml
config.example.toml
src/main.rs            clap CLI, subcommand dispatch
src/config.rs          config.toml load + merge over defaults
src/tools.rs           tool resolution, `doctor`, `install-tools`
src/proc.rs            run a tool, tee to log, parse HandBrake progress
src/naming.rs          series/episode/output-name rules      (pure)
src/mkv.rs             mkvmerge -J + mkvextract chapters -> TitleFacts
src/episodes/facts.rs  TitleFacts, blocks, chapter arithmetic (pure)
src/episodes/rules.rs  Duplicate / PlayAll / Episode rules    (pure)
src/episodes/plan.rs   episode numbering, targets, warnings   (pure)
src/cmd_rip.rs         makemkvcon info parse (pure) + rip orchestration
src/cmd_convert.rs     encode + OCR + remux orchestration
src/cmd_name.rs        name-episodes command, dry run + execute
tests/fixtures/*       recorded mkvmerge -J, chapter dumps, TINFO output
tests/episodes.rs      the classification cases, from fixtures
```

`src/episodes/` is three files rather than one because the 806-line original is
the thing this conversion exists to make readable and testable.

---

## The five entries

The eight tasks this file used to carry, split on 2026-11-29 into entries that
can each be approved or rejected on its own. The seams are where a reviewer has
something to accept: tasks 1-3 produce nothing runnable apart, so they travel
together; the arithmetic gets its own gate because it is the risky part; `rip`
and `convert` split because they fail differently and each needs a human at the
machine.

| Order | Entry | Was | Provable by a factory run |
|---|---|---|---|
| 1 | [`rust-skeleton-and-config.md`](rust-skeleton-and-config.md) | tasks 1-3 | yes |
| 2 | [`rust-episode-classification.md`](rust-episode-classification.md) | tasks 4-5 | yes, but for one side-by-side run |
| 3 | [`rust-convert-command.md`](rust-convert-command.md) | task 6 | code yes, proof no — needs a real encode |
| 4 | [`rust-rip-command.md`](rust-rip-command.md) | task 7 | code yes, proof no — needs a disc |
| 5 | [`retire-the-powershell-scripts.md`](retire-the-powershell-scripts.md) | task 8 | yes |

Each is `draft`, carrying its own verified plan, so a human sets `planned` on
one at a time and that is the pacing control.

**Work them in order, one branch at a time, merging to `main` before the next
starts.** Entries 2-4 are written against the signatures entry 1 produces, and
an implementer sees only their own entry; two of these in flight at once means
one of them is coding against a `config.rs` that has already changed. Entries 3
and 4 are independent of entry 2 and of each other, if you ever want them
concurrent. Entry 5 must be last: it deletes the only thing left to compare
against.

## Can the dark-factory plugin run this?

Yes for entries 1, 2 and 5; for 3 and 4 it can write the code but cannot prove
it works.

`run-factory` makes one pass over `docs/tasks/` and advances every task whose
next transition belongs to the agent, stopping at each human gate. The gates it
cannot pass are `draft` → `planned` and `in_review` → `approved`. That is why
the split matters: as one entry, a run would have taken `planned` →
`in_progress` → `in_review` on the whole rewrite and handed back a diff of the
entire binary, with no gate between the config struct and the deleted
`Scripts/` folder. Five entries give five gates, and a run advances exactly one
of them.

Two conditions, both satisfied as written:

- Every entry's verification is `cargo test` and `cargo clippy`. A factory run
  has no disc, no 70-minute encode and no drive letter, so any step whose proof
  needed those is named as a human's check instead of blocking the run.
- Entries 3 and 4 each end in such a step (convert a real file, rip a real
  disc). The factory can implement them and reach `in_review`; it cannot tell
  you they work.

## Answers

The open questions, as answered on 2026-11-29. The human's words are quoted;
what each one changed is beside it.

1. **Which platforms?** — *"win only"*. Portability dropped: Windows paths stay
   as defaults, the drive letter stays, winget stays, `#[cfg]` never appears.
   The justification for the rewrite moves to *Why Rust, then*.
2. **Is OCR allowed to stay Windows-only?** — *"yes"*. Moot given answer 1;
   `seconv.exe` is called exactly as it is today.
3. **Does `restructure NameEpisodes` get cancelled?** — *"set back to draft and
   implement after rust?"*, then *"cancel"*. Done:
   [`restructure-nameepisodes.md`](restructure-nameepisodes.md) is `cancelled`
   as of 2026-11-29. It asked for named passes with a test harness under the
   arithmetic, which is exactly
   [`rust-episode-classification.md`](rust-episode-classification.md) task 1, and
   the 806-line body it would have restructured is deleted by entry 5. Nothing
   was ever committed for it beyond its own task file (`510d94e`, `8160baf`), so
   there is nothing to undo.
4. **`bug: auto crop differs per file`** — *"set to draft and implement after
   rust?"*, and then, of the seconv bug, *"split seconv fix as own task, low
   priority"*. Both taken. The crop entry stays `draft`, after the port, and the
   seconv silent failure became
   [`seconv-failure-is-silent.md`](seconv-failure-is-silent.md), `draft`, `low`.
   The port therefore carries **no** deliberate behaviour change: HandBrake's
   argv is ported character for character, crop option and all, and a dropped
   OCR track keeps failing quietly until that entry is worked.
5. **JSON or TOML?** — *"use toml"*. Config becomes `config.toml` with the same
   key names, plus language arrays. See **Global constraints**, and entry 5 for
   the docs.
6. **Delete the `.ps1` files?** — *"delete ps1"*. Entry 5 deletes `Scripts/`
   outright.
7. **Toolchain floor?** — *"2021"*. Edition 2021, stable, no MSRV pin.

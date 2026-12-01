---
id: rip-truncation-is-silent
status: done
priority: high
kind: bug
branch: bug/rip-truncation-is-silent
---

# rip truncation is silent

`RipDisc.ps1` throws MakeMKV's rip output away, so a title MakeMKV truncates is
ripped, named, converted and filed in the library without a word. `titles.txt`
still looks plausible, because it is written from the `info` scan before the rip
and never compared against what the rip produced.

Found 2026-11-30 ripping Jeeves and Wooster season 1 (two discs, Nordic release,
disc label `DVDVolume`). Every one of the five raw files was about 40% of an
episode, and the whole season went through `ConvertNext.ps1` and came out as
`Jeeves - S01E01.mkv` ... `S01E05.mkv` with nothing flagged.

## What the rip actually did

MakeMKV's log for disc 1:

```
Title #1 was added (4 cell(s), 0:20:26)
Cells 1-4 were removed from title start
Cells 10-13 were removed from title end
Title #2 was added (5 cell(s), 0:21:10)
Cells 4-15 were removed from title end
Title #3 was added (3 cell(s), 0:18:23)
```

Title #1 kept 4 of 13 cells, title #2 kept 5 of 15. The content is on the disc;
MakeMKV dropped it. Cause is the DVD opening mode: the default `Auto` runs
CellWalk and falls back to CellTrim when structure protection defeats it, and
CellTrim drops cells. `Preferences -> Protection -> DVD opening mode` set to
`CellFull` or `CellWalk` is the per-disc answer, and no `settings.conf` existed,
so the default was in force.

## Why nothing noticed

- `RipDisc.ps1:162` runs `makemkvcon -r info disc:0` and `:233` runs
  `makemkvcon mkv disc:0 all` with its output going to the console only. Neither
  the `Cells ... were removed` lines nor anything else from the rip is kept.
- `titles.txt` is written at `:209-215` from the `info` scan. It recorded
  `0:20:26`, `0:21:10`, `0:18:23` for disc 1 — the post-trim durations, since
  `info` trims the same way — so the table agreed with the files and looked
  right.
- `NameEpisodes.ps1` classifies by duration and chapter count relative to the
  other titles in the folder. Five uniformly truncated titles are mutually
  consistent, so they were numbered `E01`-`E05` with no `--- check ---` line.
  5 titles, 5 episodes in the season: the count matched by coincidence.
- `ConvertNext.ps1` converted all five and wrote `.converted` markers.

What finally showed it was reading the files: no title ends with the
`Suomennos: ...` translator credit that every finished episode on this release
carries, and the already-ripped `I:\Video\Jeeves\...S02-S04` files are ~50 min
against these ~20 min.

## What the fix has to do

Compare, per title, the duration `info` reported against the duration of the
file the rip produced, and keep MakeMKV's rip output so a truncation can be read
afterwards.

Note the trap: on this disc both numbers were ~20 min and agreed, because `info`
applies the same cell trimming as the rip. So a duration comparison alone does
not catch it — the `Cells ... were removed` lines are the only direct evidence,
which is why the rip log has to be kept. Appending the rip's output to the
per-disc log beside `titles.txt`, and printing a warning when the rip output
mentions removed or skipped cells, is what would have caught this.

Open questions for the plan:

- Where the rip log belongs. `ConvertNext.ps1` already writes `<file>.mkv.log`
  per raw file; the rip has no equivalent, and its output covers a whole disc,
  not one file.
- Whether a trim should fail the rip or only warn. It is not always a loss:
  trimmed cells can be menu artifacts.
- Whether `RipDisc.ps1` should record the DVD opening mode in `titles.txt`, so a
  folder ripped under `Auto` is distinguishable later.

## Where it is fixed

`RipDisc.ps1` is being replaced by `dvdrip rip` in
[`rust-rip-command.md`](rust-rip-command.md), which ports the title scan,
`titles.txt`, staging and move-up unchanged. This is a behaviour change, so it
does not belong in that port — fix it after, in the Rust code, the way
[`seconv-failure-is-silent.md`](seconv-failure-is-silent.md) is sequenced after
[`rust-convert-command.md`](rust-convert-command.md). Fixing it in the
PowerShell script first is an option if the port slips.

## Result

Merged into `main` as `330dd09`, squashed from `bug/rip-truncation-is-silent`,
which is deleted.

Implemented in PowerShell, not
in Rust: the port has no crate yet, and a human set this `planned` now. The
`## Where it is fixed` section above said to wait for
[`rust-rip-command.md`](rust-rip-command.md) — that task ports `RipDisc.ps1`
unchanged, so it now has this behaviour to carry across as well.

What `RipDisc.ps1` does differently:

* Keeps MakeMKV's rip output in `rip-log.txt` beside `titles.txt`, appended per
  disc with a header naming the disc, `MinLengthSeconds` and the opening mode.
  The dropped-cell lines are the only direct evidence of a cut title, so they
  are no longer only on screen.
* Ends the run with `WARNING: this rip may be incomplete` and one line per
  dropped-cell report, read out of both the `info` scan and the rip. Last block
  printed, so it cannot scroll away.
* Reads each ripped file's real duration back with mkvmerge and compares it
  against the title table, while the files still carry MakeMKV's `_tNN` names.
* Records the DVD opening mode in `titles.txt`, so a folder ripped under Auto
  can be told from one ripped under CellFull.

Answers to the three open questions:

* **Where the rip log belongs** — `rip-log.txt` in the disc folder, appended.
  The rip's output covers a whole disc, so it does not fit the per-file
  `<file>.mkv.log` that `ConvertNext.ps1` writes.
* **Fail or warn** — warn, and still exit 0. The files are usually worth
  having, and which ones are is a judgement call; failing the rip would throw
  away a disc's work over cells that are sometimes just menu artifacts. The
  warning is the last thing on screen and `rip-log.txt` persists.
* **Record the opening mode** — yes, in `titles.txt`. The key's name inside
  MakeMKV's `settings.conf` is undocumented, so `Get-DvdOpeningMode` reports
  every line in that file mentioning DVDs verbatim rather than guessing at one
  key, and says `MakeMKV default (no settings.conf)` when the file is absent —
  which is itself the answer, since the default is the Auto that caused this.

Four pure helpers went into `Config.ps1`, because `RipDisc.ps1` rips a disc the
moment it is dot-sourced and nothing in it can be tested in place:
`ConvertTo-Seconds` (moved out of `RipDisc.ps1`),
`Get-TitleIndexFromRawName`, `Get-CellTrimWarnings`, `Test-DurationMatch` and
`Get-DvdOpeningMode`. `Scripts/Test-Config.ps1` is new and is the repo's first
unit tests; it follows `Test-Docs.ps1` — no parameters, exits 1 on failure.

## How to review

1. `powershell -NoProfile -File .\Scripts\Test-Config.ps1` → `ran 30 check(s)`
   then `all good`, exit 0. Written test-first; each helper was watched failing
   with `The term '<name>' is not recognized` before it existed.
2. `powershell -NoProfile -File .\Scripts\Test-Docs.ps1` → `all good`,
   121 relative links.
3. Read `Scripts/Config.ps1` from the `Reading MakeMKV's own output` banner
   down, then the diff of `Scripts/RipDisc.ps1`. The part worth arguing with is
   `Test-DurationMatch`: it cannot catch the bug in this ticket, and the comment
   says so. It is in because the backlog entry asked for it and it catches a rip
   that stopped early.
4. The regexes in `Get-CellTrimWarnings` are not anchored, because the `info`
   scan wraps the same text in a robot-mode `MSG:` line. Both forms are in the
   tests.
5. **Not run: an actual rip.** There is no disc in `J:` and no optical drive
   was attached, so the `Tee-Object` capture into `rip-log.txt` and the warning
   block at the end of a real run are unverified. What was verified is every
   decision they feed on, replayed against the real evidence: the pasted
   MakeMKV log for disc 1 produces the three expected warnings attributed to
   titles #1, #1 and #2; `I:\Work\Jeeves_S01\E01.mkv` reads back as `0:20:27`
   against the `0:20:26` in `titles.txt` and is correctly **not** warned about
   (1 s, inside the 5 s tolerance), while the same file against an untrimmed
   `0:50:12` is; and `Get-DvdOpeningMode` reports
   `MakeMKV default (no settings.conf)` on this machine, which is what the
   Jeeves rip ran under.
6. The real check is the next disc. Rip one and confirm `rip-log.txt` appears
   with MakeMKV's output in it.

## Fallout on disk, not yet cleaned

Still truncated as of 2026-12-01, kept as evidence until the discs are re-ripped:

- `I:\Work\Jeeves_S01\E01.mkv` ... `E05.mkv`, plus their `.converted` markers
  and `.mkv.log` files
- `I:\Work\Jeeves - S01E01.mkv` ... `S01E05.mkv`

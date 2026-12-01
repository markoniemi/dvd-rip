# Use cases

What this pipeline is *for*, in the terms of the person using it. The five
`docs/<Script>.md` pages say what each command's flags do; this file says what
somebody is trying to achieve and what counts as having achieved it.

Written 2026-11-29 for the Rust port
([`tasks/rust-conversion.md`](tasks/rust-conversion.md)), whose rule is
*behaviour ported, not improved*. That rule needs a written statement of the
behaviour, or the port can only be checked against the scripts' accidents. Each
case therefore names:

- **Evidence** — a real folder, log or disc proving the case is real, not imagined.
- **Covered by** — the test or human check in the port that proves it still works.
- **Standing** — `supported`, `supported, with a known bug`, `not supported,
  wanted`, or `not supported, not wanted`.

## Two roots, and which is which

The one thing a reader needs before the cases make sense: `VideoRoot` is the
**working** root, not the library.

| | Path on this machine | What lives there | Who writes it |
|---|---|---|---|
| Working root (`VideoRoot`) | `I:\Work` | `<DISC_LABEL>\*.mkv` raw rips, and the converted `*.mkv` flat beside them | `RipDisc.ps1`, `ConvertNext.ps1` |
| Library | `I:\Video` | 16 films flat, 9 show folders | **the person, by hand** |

`Scripts/config.json` sets `VideoRoot` to `I:\Work` and `MinLengthSeconds` to
`1000`, overriding the `I:\Video` / `3600` defaults in
[`Configuration.md`](Configuration.md). Nothing in the pipeline writes to
`I:\Video`, and nothing reads it.

**The pipeline's job ends at `VideoRoot`. The library is the person's** — files
are moved and renamed into it by hand, and that is deliberate, not a missing
feature. It is why the library's names are inconsistent in a way no script
produces: `King's_Speech.mkv`, `Despicable Me (2010).mkv` and
`Incredibles2.mkv` sit beside each other in three styles, and
`Jeeves and Wooster (1990) - S02E01.mkv` holds two seasons flat in one folder.
Nothing in the port may start reading or writing the library.

## Preconditions

Shared by every case; not repeated in them.

- **P1** The five tools are installed and resolvable — UC-15, UC-16.
- **P2** `MinLengthSeconds` suits the disc: ~`1000`-`1200` for TV, `3600` for
  film. At the default a 47-minute episode is skipped entirely.
- **P3** For season work, the raw folder is named `<Show>_S<nn>`
  (`The_Crown_S01`), which is what the series regex reads. The person arranges
  and renames the raw folders by hand before `name-episodes` runs.
- **P4** Only `.mkv` is in scope. A folder holding no `.mkv` yields nothing to
  do — no rename plan, no conversion, no error — and a folder that does hold
  `.mkv` is handled whatever else is in it. So `I:\Video\MuumilaaksonTarinat`
  (`.avi`, numbered with gaps, Finnish names with `ä`/`ö`) is not this
  pipeline's business, and neither are the `.jpg` files beside the Downton and
  Ghibli videos. Tested in
  [`tasks/rust-episode-classification.md`](tasks/rust-episode-classification.md)
  task 2 step 1, which is the one place a person can aim a command at such a
  folder.

---

## Setting up

### UC-15 — Fresh machine: install the five tools

- **Actor / trigger:** person at a new machine, nothing installed.
- **Steps:** `.\Scripts\InstallTools.ps1`. Watch it skip what is already there.
- **Outcome:** MakeMKV, HandBrakeCLI, MKVToolNix, Subtitle Edit and Tesseract
  installed by winget; a warning if Subtitle Edit is older than 5.4.0-beta5,
  which is the first version with `seconv.exe`.
- **Evidence:** [`InstallTools.md`](InstallTools.md); the five winget ids in
  `Scripts/InstallTools.ps1:50-80`.
- **Covered by:** [`tasks/rust-skeleton-and-config.md`](tasks/rust-skeleton-and-config.md)
  task 1 step 5 — the decision (which ids would be installed given what is
  present) is tested; winget itself is not.
- **Standing:** supported.

### UC-16 — Find out which tools are installed, and where

- **Actor / trigger:** person whose run just failed, or who moved an install.
- **Steps:** `dvdrip doctor`.
- **Outcome:** one line per tool: the path, whether it came from the config, the
  `PATH` or the default install location — and for a missing one, the config key
  that fixes it.
- **Evidence:** no equivalent today. `Scripts/config.json` names
  `MkvPropEdit_Exe` (nothing calls it any more) and omits `MkvExtract_Exe`
  (silently defaulted), and nothing tells the person either fact.
- **Covered by:** [`tasks/rust-skeleton-and-config.md`](tasks/rust-skeleton-and-config.md)
  task 1 steps 1 and 4, including the `assert_cmd` test
  `doctor_names_each_tool_its_path_and_its_source`.
- **Standing:** not supported, wanted. New in the port.

## Ripping

### UC-01 — Rip a film disc

- **Actor / trigger:** person at the machine; disc in `J:`.
- **Steps:** `.\Scripts\RipDisc.ps1 -Title Kikis_Delivery_Service`. Read the
  title table it prints.
- **Outcome:** `I:\Work\Kikis_Delivery_Service\` holding one long `*.mkv`,
  `titles.txt` recording every title with chapters, duration and whether it was
  ripped, and `rip-log.txt` holding what MakeMKV said while ripping. Lossless —
  MakeMKV copies the streams, when it hands them all over (UC-20).
- **Evidence:** `README.md:35-40`; the `titles.txt` of any ripped disc; the
  byte-for-byte match between a rip's subtitle streams and the disc's, recorded
  in [`tasks/seconv-failure-is-silent.md`](tasks/seconv-failure-is-silent.md).
- **Covered by:** [`tasks/rust-rip-command.md`](tasks/rust-rip-command.md) task 1
  steps 1 and 3; step 4 is the human's — ripping a real disc.
- **Standing:** supported.

### UC-02 — Rip a TV season disc

- **Actor / trigger:** disc in `J:` holding several ~47-minute titles plus a
  Play All.
- **Steps:** lower `MinLengthSeconds` to ~`1200` (P2), then
  `.\Scripts\RipDisc.ps1 -Title The_Crown_S01 -Index 1`.
- **Outcome:** every episode-length title ripped into
  `I:\Work\The_Crown_S01\`, `titles.txt` showing `Rip = yes` for those over the
  minimum and `no` for the rest. Title order is **not** episode order — that is
  UC-05's problem, not this one's.
- **Evidence:** `README.md:42-52`; `MinLengthSeconds: 1000` in
  `Scripts/config.json`; the Downton Abbey, Crown, Sherlock and Jeeves folders
  in the library, all of which arrived this way.
- **Covered by:** [`tasks/rust-rip-command.md`](tasks/rust-rip-command.md) task 1
  step 1 (`--minlength` decides `yes`/`no`), and
  [`tasks/rust-skeleton-and-config.md`](tasks/rust-skeleton-and-config.md) task 1
  step 1 (`config_toml_overrides_one_key_only`).
- **Standing:** supported.

### UC-03 — Rip the second disc of the same season into the same folder

- **Actor / trigger:** disc 2 of a season already partly ripped.
- **Steps:** `.\Scripts\RipDisc.ps1 -Title The_Crown_S01 -Index 4`.
- **Outcome:** the script says it is appending to the existing folder; the new
  files get a `_d2` counter before the title number (`C1_d2_t00.mkv`) so disc 2
  never overwrites disc 1; `titles.txt` is appended, not replaced.
- **Evidence:** `RipDisc.ps1:209` (`Folder exists, appending to it`) and the
  counter in `Move-RippedFiles`, `RipDisc.ps1:118-139`.
- **Covered by:** [`tasks/rust-rip-command.md`](tasks/rust-rip-command.md) task 1
  step 1 — the staging rules, including `C1_d2_t00.mkv`.
- **Standing:** supported.

### UC-04 — See what is on a disc without ripping it

- **Actor / trigger:** person holding an unknown disc, unsure what
  `MinLengthSeconds` to set.
- **Steps:** none that exist. `RipDisc.ps1` prints the title table and then
  always rips: there is no list-only mode, and the table is only written after
  the decision it would inform.
- **Outcome wanted:** the title table — ids, chapters, durations, which would be
  ripped at the current minimum — and nothing written but `titles.txt`.
- **Evidence:** `RipDisc.ps1:225-256` — table, then the unconditional
  `makemkvcon mkv disc:0 all`.
- **Covered by:** nothing. See **Gaps**.
- **Standing:** not supported, wanted.

### UC-20 — Notice that MakeMKV handed over part of a title

- **Actor / trigger:** a rip that finished normally, off a disc whose structure
  protection defeated MakeMKV's CellWalk pass.
- **Steps:** `.\Scripts\RipDisc.ps1 -Title Jeeves_S01 -Index 1`, then read the
  last block it prints.
- **Outcome:** the summary ends in `WARNING: this rip may be incomplete`, one
  line per title MakeMKV dropped cells from, and what to change —
  `Preferences -> Protection -> DVD opening mode`. `rip-log.txt` keeps MakeMKV's
  own words, and `titles.txt` records which opening mode produced its durations.
- **Evidence:** the Jeeves season 1 rip of 2026-11-30, five titles at ~40% of
  their episodes, named, converted and filed with nothing flagged — see
  [`tasks/rip-truncation-is-silent.md`](tasks/rip-truncation-is-silent.md). The
  trap is that `titles.txt` agreed with the files: the durations it records come
  from an `info` scan that trims identically, so a duration check alone cannot
  see it and the dropped-cell lines are the only direct evidence.
- **Covered by:** `Get-CellTrimWarnings` and `Test-DurationMatch` in
  `Config.ps1`, tested in `Scripts/Test-Config.ps1`. Not yet in
  [`tasks/rust-rip-command.md`](tasks/rust-rip-command.md), which ports
  `RipDisc.ps1` as it was.
- **Standing:** supported.

## Naming episodes

### UC-05 — Name a season folder's titles as episodes

- **Actor / trigger:** a ripped season folder whose files are `C1_t00.mkv`,
  `C1_t01.mkv` … in title order, which is not episode order.
- **Steps:**
  1. `.\Scripts\NameEpisodes.ps1 -DirName The_Crown_S01` — dry run, prints
     `--- titles ---`, `--- check ---`, `--- plan ---`.
  2. Read the plan. It is wrong often enough to be worth reading.
  3. `.\Scripts\NameEpisodes.ps1 -DirName The_Crown_S01 -Execute`.
- **Outcome:** the files renamed `E01.mkv`…, a `rename-log.txt` appended, and
  nothing renamed at all if any target name already exists — it stops rather
  than scattering half a season.
- **Evidence:** `README.md:44-48`; `NameEpisodes.ps1:48-52`; the complete
  `S01E01`…`S06E08` runs in `I:\Video\DowntonAbbey`.
- **Covered by:** [`tasks/rust-episode-classification.md`](tasks/rust-episode-classification.md)
  task 2 steps 1 and 3; step 4 compares the Rust plan against the script's on
  two real folders.
- **Standing:** supported.

### UC-06 — A Play All title that is itself named like an episode

- **Actor / trigger:** a disc whose Play All title lands with a name the regex
  reads as `E04`, `E08` or `E12`.
- **Steps:** as UC-05.
- **Outcome:** the 2½-hour title is classified `PlayAll` and not numbered as
  episode 4; the episodes it contains are numbered instead, and the plan says
  which title covered which.
- **Evidence:** the S05 case the script's own comments cite, recorded as a
  fixture in the port's task 1 step 1.
- **Covered by:** [`tasks/rust-episode-classification.md`](tasks/rust-episode-classification.md)
  task 1 steps 1-2 — the fixture and its expected verdicts, including the exact
  `split_at`.
- **Standing:** supported.

### UC-07 — A special or bonus feature sitting beside the episodes

- **Actor / trigger:** a disc carrying a 1:32 Christmas special beside
  47-minute episodes, or a 25-minute bonus feature.
- **Steps:** as UC-05.
- **Outcome:** the odd title becomes an `_extra` target, not `E07`, and the
  episode numbering of the rest is unaffected. A gap in the resulting numbers is
  warned about rather than silently closed.
- **Evidence:** the two cases the script's comments cite; the Downton Abbey box
  stops at `S06E08` because it has no Christmas special, recorded in the
  project memory.
- **Covered by:** [`tasks/rust-episode-classification.md`](tasks/rust-episode-classification.md)
  task 1 step 1 (both fixtures) and step 6 (`_extra` targets, the gap warning).
- **Standing:** supported.

### UC-08 — One file holding three episodes

- **Actor / trigger:** a title that really is three episodes back to back, which
  the person names `E01-E03` by hand.
- **Steps:** name the file `E01-E03.mkv` (or `E01-03.mkv`), then convert.
- **Outcome:** the tag is read as a range, the canonical form `E01-E03` is used,
  and the converted file is `The Crown - S01E01-E03.mkv`. A backwards range
  (`E03-E01`) is rejected rather than guessed at.
- **Evidence:** `Scripts/Config.ps1:62` (`Get-EpisodeTag`) and
  `ConvertNext.ps1:173`.
- **Covered by:** [`tasks/rust-skeleton-and-config.md`](tasks/rust-skeleton-and-config.md)
  task 2 step 1 — every accept and reject case for both regexes.
- **Standing:** supported.

## Converting

### UC-09 — Convert everything waiting, unattended, overnight

- **Actor / trigger:** raw folders sitting in `I:\Work`; an unattended run.
- **Steps:** `.\Scripts\ConvertNext.ps1 -Watch`. Leave it.
- **Outcome:** each raw `*.mkv` encoded to H.265 (x265, `-q 22`) with audio
  copied, subtitles OCR'd, remuxed, written flat in `I:\Work` as
  `<Show> - S01E01.mkv` or `<Folder>.mkv`; a `.converted` marker left beside the
  raw so a second pass skips it; a per-file `.log` beside the raw. One in-place
  percentage on screen, not HandBrake's firehose.
- **Evidence:** `ConvertNext.ps1:49-55, 183, 323`; the 16 converted films flat
  in the library.
- **Covered by:** [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md)
  task 1 steps 1 and 3; step 5 is the human's — one real file, end to end.
- **Standing:** supported.

### UC-10 — Convert one named file and nothing else

- **Actor / trigger:** one file to redo, a queue not to disturb.
- **Steps:** `.\Scripts\ConvertNext.ps1 -Only C1_t03.mkv`.
- **Outcome:** that file converted, every other waiting file untouched, no
  `.converted` marker written for anything else.
- **Evidence:** `ConvertNext.ps1:54`.
- **Covered by:** [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md)
  task 1 step 1 — `only_picks_exactly_that_file` (added by this task).
- **Standing:** supported.

### UC-11 — A rip that is still being written

- **Actor / trigger:** a convert pass starting while a rip is still running.
- **Steps:** as UC-09.
- **Outcome:** a file written more recently than `StableSeconds` (30 s) is
  skipped this pass and picked up on the next one. Never half-converted, never
  classified as a zero-length nonsense title.
- **Evidence:** `StableSeconds` in [`Configuration.md`](Configuration.md); the
  `-Watch` loop exists for exactly this overlap.
- **Covered by:** [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md)
  task 1 step 1, and **Review focus #3** of the spec.
- **Standing:** supported.

### UC-12 — Bitmap subtitles become searchable text

- **Actor / trigger:** a raw rip carrying DVD bitmap (VobSub) subtitle tracks.
- **Steps:** as UC-09.
- **Outcome:** each track in `SubtitleLanguages` is OCR'd by `seconv` to SRT and
  muxed in; a track tagged `und` or nothing is OCR'd as `DefaultOcrLanguage`
  (`fin`); where two tracks share a language, the sparse one is labelled
  `(OCR, forced)` and carries the forced flags, so the player picks the right
  one by default.
- **Evidence:** `ConvertNext.ps1:205-210, 298-310`.
- **Covered by:** [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md)
  task 1 step 1 — track selection, `--track-number` = mkvmerge id + 1, the remux
  argv, and the missing-`.traineddata` case. **Review focus #5**.
- **Standing:** supported.

### UC-13 — A disc whose captions are forced-only

- **Actor / trigger:** a dubbed children's disc. `BARBIE_THE_PEARL_PRINCESS`
  declares five subpicture streams (`en`, `da`, `no`, `fi`, `sv`) all with
  code extension 9 — *forced caption* — carrying two images each: a title card
  at 1:03 and a closing quote at 1:10:21.
- **Steps:** as UC-09, then open the result and look for subtitles.
- **Outcome wanted:** a two-cue subtitle track per language **is the correct
  result**, and the run says so plainly. There is no dialogue to recover: the
  disc has dubbed audio per language and no dialogue subtitles authored. What
  must never happen is the opposite — a track that failed to OCR being dropped
  in silence, which is what happened here.
- **Evidence:** [`tasks/seconv-failure-is-silent.md`](tasks/seconv-failure-is-silent.md),
  which quotes the log and records the IFO parse of `J:\VIDEO_TS\VTS_04_0.IFO`
  and the per-VOB subpicture byte counts.
- **Covered by:** [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md)
  task 1 step 1 — `sparse_srt_is_kept_not_reported_as_failure` (added by this
  task). The silent-failure half is fixed:
  [`tasks/seconv-failure-is-silent.md`](tasks/seconv-failure-is-silent.md). A
  track `seconv` exits 0 on without writing an SRT is now named on the console,
  written to the log and counted into a non-zero exit —
  `Get-OcrTrackVerdict` in `Config.ps1`, tested in `Scripts/Test-Config.ps1`.
  A two-cue track is still a success, as this use case requires.
- **Standing:** supported.

### UC-14 — Join the segments of a multi-segment title

- **Actor / trigger:** a disc that stores one film as four titles (`Emma`).
- **Steps:** convert the segments, then join them by hand with `mkvmerge`
  append. No command in this repo does the join.
- **Outcome:** one file. Today the append is **refused**: HandBrake auto-crops
  each segment on its own black bars, so they come out 706, 708 and 710 pixels
  wide and `mkvmerge` will not append mismatched widths. It cost a second encode
  of `Emma`.
- **Evidence:** [`tasks/auto-crop-differs-per-file.md`](tasks/auto-crop-differs-per-file.md).
- **Covered by:** that task. The port deliberately keeps the bug — HandBrake's
  argv is ported character for character, crop option and all.
- **Standing:** supported, with a known bug.

### UC-19 — A disc carrying more audio languages than the config keeps

- **Actor / trigger:** a Nordic release. The Barbie disc declares five audio
  streams (`en`, `da`, `no`, `fi`, `sv`).
- **Steps:** as UC-09.
- **Outcome:** HandBrake keeps the languages `AudioLanguages` lists and drops the
  rest. At the current `fin,eng,jpn` the Danish, Norwegian and Swedish dubs are
  dropped, and nothing says so. Keeping them is one config key, not a code
  change: the defaults are confirmed as wanted (answer 3), so dropping them is
  the intended behaviour and not a defect.
- **Evidence:** `AudioLanguages`/`SubtitleLanguages` in `Scripts/config.json`;
  the five declared streams in the IFO parse recorded in
  [`tasks/seconv-failure-is-silent.md`](tasks/seconv-failure-is-silent.md).
- **Covered by:** [`tasks/rust-skeleton-and-config.md`](tasks/rust-skeleton-and-config.md)
  task 1 step 1 (`language_list_accepts_array_and_string`) and
  [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md) task 1 step 3
  (the argv the lists build).
- **Standing:** supported.

---

## Gaps

What this review found, after mapping all 17 cases onto the port's tests. UC-20
was added afterwards, by
[`tasks/rip-truncation-is-silent.md`](tasks/rip-truncation-is-silent.md), and
the port does not cover it yet.

| Case | Gap | Closed by |
|---|---|---|
| UC-10 | `-Only` had no test — the flag was ported, the behaviour unasserted | test added to [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md) |
| UC-13 | nothing asserted that a *sparse* OCR result is a success | test added to [`tasks/rust-convert-command.md`](tasks/rust-convert-command.md) |
| P4 | the `.mkv`-only scope rule was assumed everywhere, tested nowhere | test added to [`tasks/rust-episode-classification.md`](tasks/rust-episode-classification.md) |
| UC-04 | no list-only mode exists, and the port does not add one | left open: `not supported, wanted`, a flag over the title parse the port already builds |

The ids run 01-16, 19 and 20: three cases written in the first draft were cut on
review as not being use cases at all — a folder this pipeline never made (a
scope rule, now **P4**), the hand-off into the library (a boundary, now *Two
roots*) and poster images (a removed feature, below). Their numbers are not
reused, because the entries under `tasks/` cite these ids.

## What is not here

Cases nobody has asked for, listed so the next reader does not take their
absence for an oversight: Blu-ray, subtitle translation, a GUI, a media-server
integration, anything touching `I:\Video` automatically, and re-encoding the
library.

**Posters.** The feature that fetched them went in `simplify scripts`. Nothing
produces, reads or deletes a `.jpg`, and nothing in the port may touch a
non-video file. The images left beside the Downton and Ghibli videos are
residue, and `Scripts/tmdb_api_key.txt` is unused and gitignored.

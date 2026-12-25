---
id: test-files
status: done
priority: high
kind: task
---

# test files

- can we generate or download raw files and mkv files that we can use for testing different phases of dvd-rip?

# Implementation Plan

## Decisions taken from your answers

- **Generate, do not download.** No public-domain sources are fetched. A generated
  file is smaller and needs no DVD authoring tools.
- **Small files, low quality.** Each generated file stays under 1 MB. Quality does
  not matter; length, chapters and tracks do.
- **Committed to the repo.** The repo is public, so every committed byte is public
  and stays in git history even if deleted later.
- **Test config with small values.** Tests run against a config where the minimum
  lengths are a few seconds, so a short file counts as a title.

## Goal

Small generated MKV and DVD subtitle files that the test suite runs each phase
against: rip, classify, convert, name and OCR. No real disc or film goes in the
repo.

## Steps

1. **Install and check tools.** ffmpeg 9.1 is installed. mkvmerge, mkvextract,
   seconv, Tesseract and HandBrake were already present. Confirm each runs from a
   fresh shell before generating anything.
2. **Test config.** `tests/config/test-config.toml`, loaded with `--config-dir`.
   Values: `MinLengthSeconds = 5`, `MinEpisodeSeconds = 3`, `MaxEpisodeSeconds = 60`.
   Other keys keep their defaults. A test that needs the real thresholds uses the
   default config.
3. **Generate the MKV.** ffmpeg makes a short test-pattern video at low bitrate and
   low resolution. `mkvmerge` muxes it with two audio tracks (fin, eng), one SRT
   subtitle track, chapter marks, and a VobSub track. Target: under 1 MB.
4. **Generate the DVD subtitle input.** A VobSub `.idx` and `.sub` pair for the OCR
   test. Whether ffmpeg or Subtitle Edit makes it is to be confirmed in step 4's
   first run; if neither can, the OCR test is marked as not run and the plan is
   revised.
5. **Skip the raw DVD folder.** The rip phase runs against a stub
   `makemkvcon64.exe` that replays recorded output. It does not read a `VIDEO_TS`
   folder, so none is generated.
6. **Store in the repo.** Generated files go in `tests/media/`. Limits: 1 MB per
   file and 3 MB in total, checked by a test that fails when a file is larger. Only
   the generator script and the expected facts (`mkvmerge -J` output) are
   fixtures in `tests/fixtures/`.
7. **One test per phase**: rip (stub replay), classify (duration and chapters from
   the MKV), convert (HandBrake on a short clip), name (`naming` on the file
   names), OCR (seconv and Tesseract on the VobSub pair).
8. **Overlap check** with `test pipeline on generated media` (draft). See open
   question 2.

## Open questions

1. **Size limits.** Are 1 MB per file and 3 MB in total acceptable? Change either and
   I'll update the test.
2. **Overlap.** Should this task be folded into `test pipeline on generated media`?
   My recommendation: yes, because both generate the same files. Cancelling is
   yours, so tell me which task to cancel.
3. **Public repo.** Committed media is public and stays in history. Are you happy
   with that for files this small?

### answers
1. lets check public domain first
2. would synthentic files be smaller? if we can find a suitable file, i would not have to install dvd authoring tools
3. What is the video or raw file size needed? i want to store them in repo. 
4. same, should i cancel/delete one task?

## Progress (in_progress)

Done:
- Tools checked from a fresh PATH: ffmpeg 9.1, mkvmerge 103, seconv, Tesseract 5.5, HandBrakeCLI.
- `tests/media/make-media.ps1` regenerates the media. Output committed:
  - `test-show-s01e01.mkv`: 204,873 bytes. 60 s, 4 chapters, video, two audio
    tracks (fin, eng), an SRT track and a VobSub track.
  - `test-subs.idx` and `test-subs.sub`: 10,086 bytes together, for OCR.
  - Total about 215 KB, under the limits below.
- `tests/media/test-config.toml`: `MinLengthSeconds = 5`, `MinEpisodeSeconds = 3`,
  `MaxEpisodeSeconds = 120`. The file is named so `.gitignore`'s `config.toml`
  pattern does not match it.
- `tests/media.rs`: six tests. Size limits, test config values, classify (duration
  and chapters), subtitle tracks, HandBrake convert, naming.

Changed from the plan:
- Size limits: 300 KB per file and 1 MB total, as you asked. The plan said 1 MB and 3 MB.
- The test config is read with `Config::from_toml_str`, not `--config-dir`.
- `MaxEpisodeSeconds` is 120, not 60, because the 60 s file runs 60.007 s.
- The naming test uses `Test_Show_S01`, which checks the underscore rule.

Not done:
- Rip phase: the stub `makemkvcon64.exe` and its replay test.
- OCR phase: seconv and Tesseract on `test-subs`. Not yet known whether seconv
  can OCR a VobSub pair to text.
## Progress (update)

Done since the last note:
- Rip: `tests/rip.rs` runs `tests/fixtures/makemkvcon-stub.ps1` through
  `run_logged`. The stub replays `tests/fixtures/makemkv-no-drive.txt`, a real
  recording of `makemkvcon64 -r info disc:0` with no drive attached. Every
  recorded line must appear in the log. A missing tool must be an error.
- OCR: `tests/ocr.rs` runs seconv on `tests/media/test-subs.idx` with Tesseract
  on PATH. The recognised text is "Hello from the test." and "Second line of
  subtitles.", with the first cue at 00:00:02,000.

Found while doing this:
- seconv needs Tesseract on PATH to run OCR. Tesseract is at
  `C:\Program Files\Tesseract-OCR` and is not on PATH by default. The test adds it
  to the child's PATH. The convert command that runs seconv later must do the
  same, and `dvdrip doctor` does not check it yet.

Not covered yet:
- Title parsing. The recording has no titles, so the TINFO lines that
  `Scripts/RipDisc.ps1` reads are not replayed. That needs a disc.
## How to review

1. Read `tests/media/make-media.ps1`, then run it in a copy outside the repo. It
   should print three files: the episode MKV (about 205 KB), `test-subs.idx`
   (1,894 bytes) and `test-subs.sub` (8,192 bytes). Running it in the repo
   rewrites the committed media with new IDs, so don't.
2. Check the episode's tracks: `mkvmerge -J tests\media\test-show-s01e01.mkv`
   should list one video track, two audio tracks (fin, eng), and two subtitle
   tracks (SRT and VobSub), with a duration of about 60 s.
3. Run `cargo test`. Expected: all suites pass, including `tests/media.rs` (6),
   `tests/rip.rs` (2) and `tests/ocr.rs` (1). Those three need the tools
   (mkvmerge, mkvextract, HandBrakeCLI, seconv, Tesseract) on this machine.
   Tesseract is at `C:\Program Files\Tesseract-OCR` and is not on PATH by default;
   the OCR test adds it to the child process only.
4. Run `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
   Expected: both exit 0.
5. Rip test: the stub replays `tests/fixtures/makemkv-no-drive.txt`, which is real
   `makemkvcon64 -r info disc:0` output from this machine with no drive. This tests
   the process and log path only. Title parsing (the TINFO lines `RipDisc.ps1`
   reads) is not tested, because there is no disc.
6. OCR test: the recognised text is "Hello from the test." and "Second line of
   subtitles.". Real output, checked by hand.

Changes made in review:
- `/simplify` (commit 89e0dfb): the shared helpers moved to `tests/common/mod.rs`,
  and `convert` uses `TempDir`.
- `/code-review` (medium), five findings:
  - Applied: `make-media.ps1` now checks every tool's exit code, starts from an
    empty folder, and finds tools on PATH before the default path. The stub sets
    `$ErrorActionPreference = 'Stop'`. The OCR failure message shows stderr.
    `handbrake_encodes_the_episode` is the name for the HandBrake test, since it
    checks HandBrake, not dvdrip code.
  - Applied: the OCR cue check now asserts only the start time, not the end.
  - Not applied: the reviewer said the mkv header wrongly names mkvextract. It
    doesn't. `facts_for` calls `mkvextract chapters`, so the header stays.
  - Not applied: the reviewer said the OCR end time was 06,000. The earlier run
    gave 05,993, and the new assertion doesn't depend on it.

Not run here: a fresh-machine install. The generator was run from a copy outside
the repo, and produced the same file sizes.
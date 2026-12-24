---
create_branch: true
create_pull_request: false
---

# Task Backlog

Inbox for new tasks. A human adds an entry; the AI turns it into a task file. See
`README.md` for how. The rules come from the `task` plugin, not from this
directory.

The frontmatter above is this project's configuration. `create_branch` decides
whether a task may have its own branch; `create_pull_request` decides whether
reaching `in_review` opens a pull request on GitHub, or a merge request on GitLab.
Each key is a ceiling: `false` takes the thing away from every task, whatever else
is written down. Edit them here and the next task follows them.

Entry format: `### [<kind>: ]<short title> [<status>, <priority>]` plus a short
explanation. Once the AI has created the task file, it adds a `file: <link>` line
under the heading and keeps the brackets up to date as the status changes. An entry
is removed when its task is cleaned, so this file shows open work only.

Keep a heading short and plain: it becomes the task file's name, and the branch
name when the project uses branches.

Kinds, written before a colon, decide what the branch is called and nothing else:

* `feature: add a login page` - branch `feature/add-a-login-page`.
* `bug: duplicate invoice rows` - branch `bug/duplicate-invoice-rows`.
* `task: bump the version` - branch `task/bump-the-version`.

**No prefix means `task`.** The prefix is dropped from the file and branch name, so
`feature: add a login page` gives `add-a-login-page.md`. A word before a colon that
is not one of the three is simply part of the title.

Statuses:

* `draft` - written down, not planned yet.
* `planning` - a human asked the AI to plan it.
* `planned` - cleared to implement. Either a plan is written and waiting for a
  human to verify it, or you set `planned` yourself **with no plan** in the task
  file, which waives the plan and tells the AI to go straight to the code.
* `in_progress` - the AI is implementing it.
* `in_review` - the implementation is ready, waiting for review.
* `changes_requested` - review asked for changes.
* `approved` - review passed, ready to land.
* `done` - merged, or committed on `main` when the project uses no branches.

Priorities: `high` | `medium` | `low`.

---

## Backlog

### bug: auto crop differs per file [draft, medium]

file: [auto-crop-differs-per-file.md](auto-crop-differs-per-file.md)

`ConvertNext.ps1` passes no crop option, so HandBrake auto-crops each file on
its own black bars. Titles off one disc come out at different widths (706, 708,
710) and `mkvmerge` then refuses to append them, which cost a second encode of
the four-segment `Emma`. Decide whether to disable cropping or to hold one crop
per folder.

### feature: rust conversion [cancelled, high]

file: [rust-conversion.md](rust-conversion.md)

- current scripts are win specific, might as well create rust implementation. create a plan for conversion.
- can this be implemented with dark-factory-plugin?

**Split into the five entries below on 2026-11-29 — do not implement this one.**
`cancelled` here means superseded; the file lives on as their shared spec.

### feature: rust skeleton and config [in_review, high]

file: [rust-skeleton-and-config.md](rust-skeleton-and-config.md)

Entry 1 of 5 from `rust conversion`. The crate, `config.toml`, tool resolution,
the tool runner, `doctor` and `install-tools`. Everything else is written
against what this produces, so it lands first.

### feature: rust episode classification [draft, high]

file: [rust-episode-classification.md](rust-episode-classification.md)

Entry 2 of 5 from `rust conversion`. The ~500 lines of duration and chapter
arithmetic, ported behind fixtures, plus `dvdrip name-episodes`. Supersedes
`restructure NameEpisodes`. Needs entry 1 merged.

### feature: rust convert command [draft, medium]

file: [rust-convert-command.md](rust-convert-command.md)

Entry 3 of 5 from `rust conversion`. `dvdrip convert` — encode, OCR, remux.
Behaviour ported unchanged, bugs and all. Needs entry 1 merged. Proving it
works needs a real encode, so a factory run can implement but not verify it.

### feature: rust rip command [draft, medium]

file: [rust-rip-command.md](rust-rip-command.md)

Entry 4 of 5 from `rust conversion`. `dvdrip rip` — the MakeMKV title scan,
`titles.txt`, staging and move-up. Needs entry 1 merged. Ripping a real disc is
the human's check.

### retire the powershell scripts [draft, low]

file: [retire-the-powershell-scripts.md](retire-the-powershell-scripts.md)

Entry 5 of 5 from `rust conversion`. Deletes `Scripts/` and rewrites the docs
around `dvdrip`. Must be last: it removes the fallback.

### feature: init command [planning, low]

- init command that asks user for config values.

### test pipeline on generated media [draft, medium]

Run the tool-dependent parts of the pipeline in CI on small generated media, and
keep the real rip and the real disc checks manual.

- GitHub runners cannot rip: no optical drive, no MakeMKV key, and no disc or ISO
  can be committed. The rip and the real-disc checks stay a human checklist.
- Every push: `cargo test`, `clippy -D warnings` and `fmt --check` on a Windows
  runner.
- mkvmerge and mkvextract: tests on a small generated `.mkv` with chapters (an
  ffmpeg test pattern, a few MB).
- Subtitles: a synthetic DVD subtitle file (VobSub, made with ffmpeg if it has
  libass, or Subtitle Edit) runs seconv and Tesseract end to end. Cases: normal
  OCR; a track seconv drops (exit 0, no SRT), which must exit 1 with the track
  counted; a forced-only track with two cues, which must count as a success
  (UC-13).
- Rip logic: tests against a stub `makemkvcon64.exe` that replays recorded
  MakeMKV output, covering the rip log, the cell-trim warnings and the duration
  check.
- Rules: no film or episode video is committed. Only small generated clips and
  text recordings, each well under GitHub's file size limit. A synthetic subtitle
  does not reproduce real disc quirks (forced flags, `code_ext`, the cp1252
  banner), so a real disc check stays manual.
- Open: ffmpeg is not installed on the dev machine. Installing it (winget
  `Gyan.FFmpeg`) needs the human's OK. Whether the HandBrake encode runs in CI or
  only locally is undecided.

### skills [in_progress, high]

file: [skills.md](skills.md)

- we need skills:
  - rust best practices skill
  - review skill that can minimize code
  - ponytail
  - superpowers
  - 
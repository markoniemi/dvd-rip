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

### first frame [done, medium]

file: [first-frame.md](first-frame.md)

Windows and many applications show videos as icons, and show first frame as icon. Is it possible to set the poster image as first frame or video?

### documentation [done, low]

file: [documentation.md](documentation.md)

- Does the help text have to be in script file? What if it was in a separate md file? 
- Root readme could just contain short instructions and reference other md files.
- would it make sense to have md named like the script?

### simplify scripts [done, low]

file: [simplify-scripts.md](simplify-scripts.md)

- suggest how to simplify scripts
- what features can be dropped?
- is there an optional feature that would remove much code from scripts?
- poster image feature can be dropped.

### bug: auto crop differs per file [draft, medium]

file: [auto-crop-differs-per-file.md](auto-crop-differs-per-file.md)

`ConvertNext.ps1` passes no crop option, so HandBrake auto-crops each file on
its own black bars. Titles off one disc come out at different widths (706, 708,
710) and `mkvmerge` then refuses to append them, which cost a second encode of
the four-segment `Emma`. Decide whether to disable cropping or to hold one crop
per folder.

### restructure NameEpisodes [cancelled, low]

file: [restructure-nameepisodes.md](restructure-nameepisodes.md)

Split off from `simplify scripts`, which left it alone deliberately.

`NameEpisodes.ps1` is ~970 lines, of which the last ~500 are one
straight-line main body after the final function. Splitting it into named
passes - read facts, classify, plan renames, report or apply - is what
would make it readable. It is also the riskiest change in the repo: it
holds the duration and chapter arithmetic, and nothing tests it. Worth
considering what a test harness for it would look like first.

### feature: rust conversion [cancelled, high]

file: [rust-conversion.md](rust-conversion.md)

- current scripts are win specific, might as well create rust implementation. create a plan for conversion.
- can this be implemented with dark-factory-plugin?

**Split into the five entries below on 2026-11-29 — do not implement this one.**
`cancelled` here means superseded; the file lives on as their shared spec.

### feature: rust skeleton and config [draft, high]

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

### bug: rip truncation is silent [done, high]

file: [rip-truncation-is-silent.md](rip-truncation-is-silent.md)

`RipDisc.ps1` throws MakeMKV's rip output away, so a CellTrim truncation passes
unnoticed: `titles.txt` looked plausible while the five Jeeves S01 raws held
about 40% of each episode and the whole season converted. Check each ripped
file's real duration against the duration `info` reported for its title, and
surface the `Cells ... were removed` lines MakeMKV prints.

### bug: seconv failure is silent [done, low]

file: [seconv-failure-is-silent.md](seconv-failure-is-silent.md)

Split out of `rust conversion` so the port changes no behaviour. seconv reports
it found a subtitle image, then fails, the track is dropped and the run still
exits 0 with nothing on screen. Fix after `rust convert command`.

### feature: init command [planning, low]

- init command that asks user for config values.

### use cases [done, high]

file: [use-cases.md](use-cases.md)

- write and review use cases before rust implementation

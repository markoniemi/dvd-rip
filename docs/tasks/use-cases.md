---
id: use-cases
status: done
priority: high
kind: task
branch: task/use-cases
---

# use cases

- write and review use cases before rust implementation

# Implementation Plan

**Goal:** `docs/UseCases.md` — what the pipeline must do, in the user's terms,
reviewed and agreed before the Rust port starts, so the port is checked against
intent instead of against the scripts' accidents.

**Why now:** the port is explicitly *behaviour ported, not improved*
([`rust-conversion.md`](rust-conversion.md), **Global constraints**). That rule
only works if "behaviour" is written down somewhere other than the code. Today
it is not: `docs/*.md` are five per-command reference pages — flags and
parameters, one page per script — and the only statement of intent above that
level is the spec's five-item **Review focus**, which I wrote by guessing at
what a rewrite could quietly lose. Use cases are the missing layer, and they are
cheapest now: a case nobody wants stops being ported, and a case nobody noticed
gets a test before the code exists.

**Deliverable:** one new file, `docs/UseCases.md`. No code. Each case has a
fixed shape:

| Field | What goes in it |
|---|---|
| Id | `UC-01`, stable once written — the rust entries will cite it |
| Title | what the user is trying to do, in their words |
| Actor | the person at this machine, or an unattended run |
| Trigger | what starts it: a disc in `J:`, files waiting in `I:\work`, a fresh machine |
| Steps | user actions and what they see — never function names |
| Outcome | the files, names and messages that mean it worked |
| Evidence | a real folder, disc or log that shows the case is real, not imagined |
| Covered by | the rust entry and the specific test or human check that proves it |
| Standing | `supported` / `supported, with a known bug` / `not supported, wanted` / `not supported, not wanted` |

**Verification:** no `cargo`, no disc. The doc is right when every case has a
non-empty **Evidence** and **Covered by** cell, and a human has read the list
and agreed it is the job. An empty cell in either column is a defect in the
doc: `Evidence` empty means the case was invented, `Covered by` empty means the
port can lose it silently. The review gate this task reaches **is** the "review"
in its title.

---

### Task 1: Draft the cases from evidence

**Files:** Create `docs/UseCases.md`.

- [ ] **Step 1: Inventory the surface.** Read the parameter blocks of the five
  scripts and the five `docs/*.md` pages, and list every flag a user can
  actually pass. A use case list that cannot account for a flag is incomplete;
  a flag no case needs is a candidate for deletion, and gets named as such.
- [ ] **Step 2: Inventory the real library** under `I:\Video`, which is the
  only honest source of what this pipeline is for. Observed 2026-11-29, nine
  folders — `Barbie`, `DowntonAbbey`, `Ghibli`, `HarryPotter`, `JaneAusten`,
  `Jeeves`, `MuumilaaksonTarinat`, `Sherlock`, `TheCrown` — in at least four
  distinct shapes, each of which the cases must account for:
  - flat one-file-per-film (`Ghibli`: `KikisDeliveryService.mkv`),
  - a season library (`DowntonAbbey`: `Downton Abbey - S01E01.mkv`),
  - a show with a year in its name and several seasons flat in one folder
    (`Jeeves`: `Jeeves and Wooster (1990) - S02E01.mkv`),
  - content this pipeline never made: `MuumilaaksonTarinat` is `.avi`, numbered
    with gaps (`00`, `01`, `02`, `04`…), with `ä`/`ö` in the names.

  Note also the `.jpg` files left beside the Downton and Ghibli videos — residue
  of the poster feature dropped by `simplify scripts`. Whether leaving them
  alone is a case is open question 4.
- [ ] **Step 3: Write the cases.** The draft list, to be corrected against the
  evidence rather than taken on faith:

  | Id | Case |
  |---|---|
  | UC-01 | Rip a film disc — one long title, into `I:\work\<LABEL>\` |
  | UC-02 | Rip a TV season disc — several ~47-minute titles plus a Play All, `MinLengthSeconds` lowered |
  | UC-03 | Rip the second disc of the same season into the same folder (the `_d2` counter) |
  | UC-04 | See what is on a disc without ripping it |
  | UC-05 | Name a season folder's titles as episodes: dry run, read it, then `--execute` |
  | UC-06 | A disc whose Play All title is itself named `E04`/`E08` must not become an episode |
  | UC-07 | A special or bonus feature beside the episodes becomes `_extra`, not `E07` |
  | UC-08 | One file holding three episodes stays `E01-E03` |
  | UC-09 | Convert everything waiting, unattended, overnight |
  | UC-10 | Convert one named file and nothing else |
  | UC-11 | A raw file a rip is still writing is skipped, not half-converted |
  | UC-12 | Bitmap subtitles are OCR'd to SRT, and a forced-only track is labelled `(OCR, forced)` |
  | UC-13 | A disc carrying forced-only captions (`Barbie`): two cues per language **is** the right outcome, not a failure |
  | UC-14 | Append the segments of a multi-segment title into one file (`Emma`, four parts) |
  | UC-15 | Fresh machine: install the five tools |
  | UC-16 | Find out which tools are installed and where |
  | UC-17 | A library folder this pipeline never made (`.avi`, gaps, `ä`/`ö`) is left alone |

- [ ] **Step 4: Fill Evidence and Standing for every case.** Evidence is a
  path, a log or a disc that exists — `I:\Video\Ghibli`, the
  `L1_t00.mkv.log` from `BARBIE_THE_PEARL_PRINCESS`, the `titles.txt` of a
  season disc. A case with nothing to point at is marked `not supported,
  wanted` or deleted; it does not get invented evidence. UC-14 is
  `supported, with a known bug` — [`auto-crop-differs-per-file.md`](auto-crop-differs-per-file.md).
- [ ] **Step 5: Commit.**

### Task 2: Review the cases against the port

**Files:** Modify `docs/UseCases.md`, `README.md`,
[`rust-conversion.md`](rust-conversion.md), and whichever of the five rust
entries gains a test.

- [ ] **Step 1: Fill the Covered by column.** For each case, find the test or
  the human check in the five rust entries that proves it, and cite it exactly
  (entry file, task, step). Cases with no such step are the finding of this
  task.
- [ ] **Step 2: List the uncovered cases** in a short section at the end of
  `docs/UseCases.md`, with one line each saying what is missing.
- [ ] **Step 3: Close each gap one of two ways** — add the test to the rust
  entry that owns the code, in that entry's own step style, or record the case
  as `not supported, not wanted` with the reason. No third option: a case left
  with an empty cell is the failure this task exists to prevent.
- [ ] **Step 4: Map the spec's Review focus onto the cases.** Add the use-case
  id beside each of the five existing items in
  [`rust-conversion.md`](rust-conversion.md), and append any new item as `#6`
  onward. **Do not renumber 1-5** — all five rust entries cite those numbers in
  their *Review-focus tests this entry owns* sections.
- [ ] **Step 5: Link `docs/UseCases.md` from `README.md`.** The links test in
  [`retire-the-powershell-scripts.md`](retire-the-powershell-scripts.md) will
  then keep it reachable.
- [ ] **Step 6: Commit.**

## Open questions

1. **Scope.** Only what the scripts do today, or also what you want them to do?
   Recommendation: both, with `Standing` telling them apart — the wishlist cases
   are what stop the port from cementing today's limits by accident. Say if you
   want today-only.
2. **Does this gate the Rust work?** The entry says *before rust
   implementation*. Recommendation: it gates entries 2-4
   (`episode classification`, `convert`, `rip`), which are the behaviour, and
   **not** entry 1 (`skeleton and config`) — a crate, a config loader and tool
   resolution cannot be changed by anything a use case says, so entry 1 can be
   set `planned` now and run in parallel. Tell me if you would rather nothing
   starts until the cases are agreed.
3. **Languages.** `AudioLanguages = fin,eng,jpn` and `SubtitleLanguages =
   fin,eng` are the current defaults. Still right, or does a case want more
   (`swe`, `dan`, `nor` — the Barbie disc carries all of them)?
4. **The leftover `.jpg` posters.** Is "the library holds poster images beside
   the videos, leave them alone" a use case to keep, or just history from the
   dropped feature? It decides whether anything in the port may touch a
   non-video file.
5. **Foreign content in the library.** Must `name-episodes` and `convert`
   provably leave a folder like `MuumilaaksonTarinat` untouched? If yes it is a
   real test in entry 2, not just a note.
6. **How files reach `I:\Video`.** `Jeeves` holds two seasons flat, with a year
   in the show name, which no script produces from a folder called
   `Jeeves_S02`. Is there a manual move-and-rename step at the end that the
   docs never wrote down? If so it is UC-18 and the port should know about it.
7. **Format.** One `docs/UseCases.md`, or a Use cases section inside each
   existing `docs/<Script>.md`? Recommendation: one file — the valuable cases
   (UC-03, UC-05, UC-14) cross two or three commands, and splitting them by
   command is what lost them in the first place.

## How to review

On branch `task/use-cases`, one commit, `450f747`.

1. **Read [`../UseCases.md`](../UseCases.md)** — start with *Two roots, and
   which is which*. If that table is wrong, nothing after it is right.
2. **Check the four judgement calls**, which are the only places I decided
   rather than recorded:
   - **UC-19** — your answer 3 was *"yes"* to a two-part question, and I read it
     as *the current defaults are right*. So the Barbie disc's Danish,
     Norwegian and Swedish dubs being dropped is written down as intended
     behaviour. If you meant *yes, add them*, this case and
     `Scripts/config.json` both change.
   - **UC-04** (see a disc without ripping) — recorded `not supported, wanted`.
     It does not exist today and the port does not add it.
   - **UC-13** — the forced-caption disc is written as a *success*: two cues per
     language is the right answer, and the bug is the opposite failure.
   - **The boundary at `VideoRoot`** — the hand-off into `I:\Video` is written
     as a human step the port must never automate, in *Two roots, and which is
     which*. That came from your answer 6.
3. **Run the links test**:

   ```powershell
   .\Scripts\Test-Docs.ps1
   ```

   Expect `checked 4 script(s) with parameters, 22 markdown file(s), 115
   relative link(s)` then `all good`. Ran it — that is its real output.
4. **Check no case is hollow** — every case must carry all three accounting
   fields:

   ```powershell
   $f='docs\UseCases.md'
   foreach ($p in '^### UC-','\*\*Evidence:','\*\*Covered by:','\*\*Standing:') {
       "{0,-20} {1}" -f $p, (Select-String -Path $f -Pattern $p).Count
   }
   ```

   Expect `17` four times. Ran it.
5. **Read the three-row Gaps table** at the end of `UseCases.md`, then the diff
   to the three task files it names — three tests added
   (`only_picks_exactly_that_file` and
   `sparse_srt_is_kept_not_reported_as_failure` in the convert entry,
   `a_folder_without_mkv_yields_nothing_to_do` in the classification entry) plus
   Review focus `#6` and `#7` in the spec. Numbering 1-5 untouched, as planned.

## Review round 1

Asked 2026-11-29: *"are uc-17, uc-18 or uc-20 needed at all?"* Answer: no, none
of the three was a use case. Cut, and their substance kept where it belongs:

| Cut | What it really was | Where it went |
|---|---|---|
| UC-17, a folder this pipeline never made | a scope rule, and a duplicate of precondition **P4** four lines above it. Its evidence was also unreachable: `MuumilaaksonTarinat` is in `I:\Video`, which nothing scans | **P4**, expanded, with the test cited |
| UC-18, the hand-off into the library | a boundary, with `Covered by: nothing, deliberately` | *Two roots, and which is which*, as an explicit boundary paragraph |
| UC-20, poster images | a removed feature, with no actor and no steps | one paragraph under *What is not here* |

One test went with them: `a_folder_without_mkv_yields_nothing_to_do` was
dropped from the **convert** entry, because `convert` walks `VideoRoot` itself
and cannot be aimed at an out-of-scope folder. It stays in the classification
entry, where `name-episodes --dir-name X --root …` genuinely can be. Review
focus `#6` therefore has one owner, not two.

17 cases now, numbered 01-16 and 19. **The ids were not renumbered** — the five
rust entries and the spec cite them.

```powershell
git diff main..task/use-cases --stat
```

### answers

1. both
2. implementation also waits on dark-factory implementation
3. yes
4. no posters
5. dont know, lets assume all dirs with mkv are handled
6. lets assume human re-arranges dirs before conversion is attempted
7. one file
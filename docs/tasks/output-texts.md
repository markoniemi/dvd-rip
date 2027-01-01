---
id: output-texts
status: done
priority: high
kind: task
---

# output texts

- are texts localized?
- provide some example outputs from rip and convert, and check that they make sense and are not too long.

# Implementation Plan

**Goal:** the text `dvdrip rip` and `dvdrip convert` print lives in a locale file,
not in the code, so it can be translated later without touching Rust. Every line is
checked for sense and length, and sample output is recorded.

**Decisions taken from the answers:**

* The library is **rust-i18n**, chosen in chat and recorded in the task's answers.
* English is the only language now. A second language is a new file in `locales/`.
* The line cap is 100 characters, the default, until you say otherwise.
* Samples come from the recorded fixture and the test raw files. Real-disc output
  is yours to paste later; the factory has no drive.

**Design:**

* `locales/en.toml` holds every message. Keys are flat dotted names such as
  `"rip.no_main_feature"`. Values use rust-i18n's `%{name}` placeholders.
* `src/lib.rs` calls `i18n!("locales", fallback = "en")` once. The crate macro
  `#[macro_use] extern crate rust_i18n;` makes `t!` available everywhere.
* Call sites use `t!("rip.no_main_feature", path = display)`. No loader of our own.
* Locale files are embedded at compile time, so the binary needs no file beside it.

**Steps:**

1. **Add the dependency.** `rust-i18n` in `Cargo.toml` at the current release,
   checked when implementing. Run `cargo build` and record the version in the
   task's `## How to review`.
2. **Inventory.** List every user-facing string in `src/cmd_rip.rs` and
   `src/cmd_convert.rs`: the `println!`, `eprintln!` and `anyhow!` literals. Each one
   becomes a key. `src/cmd_name.rs` and `src/main.rs` are out of scope here.
3. **Write `locales/en.toml`** with every key, and move the strings into
   `t!` calls. Output must stay the same apart from the moved text, so the existing
   tests in `tests/convert.rs` and `tests/rip_parse.rs` still pass unchanged.
4. **Test the catalogue.** One test scans `src/cmd_rip.rs` and `src/cmd_convert.rs`
   for `t!("...")` keys and fails on any key missing from `locales/en.toml`, or any
   key in the file that no command uses. A second test checks that each `%{name}` in
   a value is passed by the call site that uses it.
5. **Capture samples.** Run `dvdrip rip` against
   `tests/fixtures/makemkv-info-downton.txt` with a stub MakeMKV that replays the
   fixture and writes no MKV. Run `dvdrip convert` on a test raw file with no real
   encode. Keep the console text, `titles.txt`, `rip-log.txt` and the `.log` beside
   the raw file.
6. **Check each line.** Flag any line over 100 characters and any message that
   repeats a path printed on the line above. Shorten the message in
   `locales/en.toml`, not in code.
7. **Record** the samples in `## How to review` as short excerpts, not full logs.

**Checks:** `cargo test`, `cargo clippy --all-targets -- -D warnings`,
`cargo fmt --check`. Real encodes and a real disc remain the human's check.

**Not in this task:** the PowerShell scripts keep their own strings; they are being
retired.

# Open questions for plan review

1. **Scope.** Only `cmd_rip.rs` and `cmd_convert.rs` move now. Do you want
   `cmd_name.rs` and `main.rs` in this task too?

### answers

1. are texts in a separate file and not in code? no need for other languages, as long as localization is possible.
2. dunno
3. example outputs that one might get from ripping and converting a disc.
4. (library question, answered in chat) use rust-i18n.

## How to review

Checks, on `main` after commit `b2c6d6c`:

- `cargo test`: every binary passes. `cargo test --test messages` passes 3/3.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo fmt --check`: clean.
- Not run: the MSRV. `rust-version` is 1.82, and rust-i18n 4.2.4 plus its
  dependencies were built with the installed toolchain only.

Review done: `/simplify` (commit `6e002a9`) and `/code-review` medium (findings
fixed in `b2c6d6c`).

Fixed in review: the `pair` line keeps its leading space.

Deliberate output changes, for the reader:

- `   encode   done` no longer repeats the output path, since the `done` line
  right below prints it (plan step 6).
- Drive line: `Drive J: disc label ...`. The old `Drive J:: disc label` double
  colon came from the message adding `:` after a drive letter that already has one.

Skipped, with reasons:

- Golden-text tests for the wording: the catalogue test checks keys and
  placeholders, not wording. Wording is the human's review.
- Typed accessors generated from `en.toml` in a `build.rs`, which would turn a
  missing key into a compile error. A redesign of the approved plan. Follow-up.
- A loader of our own instead of rust-i18n: rejected, since rust-i18n is the
  library you chose.
- Two-level flatten of the catalogue: kept the recursive one, because `[convert.reason]`
  is a third level.
- `cmd_name.rs` still prints its own "Skipping (still being written)" line. It is
  outside this task's scope and the catalogue test cannot see it. Follow-up.

Human check: run `dvdrip rip` and `dvdrip convert` on a real disc and a real encode.
Console samples from the stub runs, with the scratch paths shortened:

```
 Drive J: disc label G7_56761D1
 Raw output folder: ...\Sample3_S01
Title  Duration  Chapters  Source  Rip
t00    2:40:35   18                yes
t01    1:05:37   6                 yes
t02    0:47:31   6                 no
t03    0:47:27   6                 no
 Title table appended to: ...\Sample3_S01\titles.txt
 Ripping (MakeMKV output goes to rip-log.txt)...
 MakeMKV exit 0
 Renaming episodes, starting at E01:
 C1_t00.mkv -> E01.mkv
 C1_t01.mkv -> E02.mkv
 Rip completed. This disc produced:
 - E01.mkv
 - E02.mkv
```

```
Sample3_S01\E01.mkv -> Sample3 - S01E01.mkv
   encode   done
   done     ...\Sample3 - S01E01.mkv
```

The stubs are `.cmd` files in the scratch folder, not in the repo. MakeMKV and
HandBrake were replaced; the real tools were not run. Lines over 100 characters
come from printed paths, which are not shortened.

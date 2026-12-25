---
id: skills
status: done
priority: high
kind: task
---

# skills

- we need skills:
  - rust best practices skill
  - review skill that can minimize code
  - ponytail
  - superpowers

# Implementation Plan

## What is already installed

Checked on this machine:

| Item | State |
| :- | :- |
| superpowers | Installed plugin. Process skills: brainstorming, TDD, debugging, review. |
| ponytail 5.2.0 | Installed plugin. A terse "one line, it works" coding style. |
| caveman | Installed plugin. Terse replies. |
| `/simplify` | Built in. Reuse and simplification cleanups on changed code. |
| `/code-review` | Built in. Correctness review of a diff. |
| Rust best-practices skill | **Not installed.** The gap. |

## Steps

1. **Decide each item** (open question 1). Use what is installed, write a new
   skill, or drop it. Record the decision in this file under `## Result`.
2. **Rust best-practices skill**, if it is written. Put it at
   `.claude/skills/rust-best-practices/SKILL.md`. Its content comes from
   Context7 docs for clap, serde and toml, plus the clippy lints this crate
   already passes (`cargo clippy --all-targets -- -D warnings`). Test it by
   running it on this crate and checking that it finds nothing the crate does
   not already pass.
3. **Review skill**, only if `/simplify` does not meet the request (open
   question 4). Otherwise document how to use `/simplify` for it.
4. **Make the skills available here.** Project-level enablement in
   `.claude/settings.json`, or a note in `README.md`, depending on the answer to
   open question 2.
5. **Verify.** In a fresh session, invoke each skill once on the `dvdrip` crate
   and record the result under `## How to review`.

## Open questions for the human

1. **Scope.** This repo only, or every repo? A user-level skill is shared; a
   project skill is committed with this code.
2. **ponytail and superpowers are already installed.** Does "skills" mean making
   them active in this repo, or something else?
3. **Rust best practices.** Write it ourselves, or install an existing one? If we
   write it, which sources count: Context7 docs, the clippy lint list, the Rust
   API guidelines?
4. **Review skill.** How does it differ from `/simplify` and `/code-review`?
   "Minimise code" can mean fewer lines, fewer dependencies or fewer
   abstractions. Which one?
5. **The fourth bullet is blank** in the backlog entry. Was anything missing?

### answers

1. this
2. ok
3. find good ones
4. perhaps agens file that says implement phase should review as well

## How to review

1. Read `.claude/skills/rust-best-practices/README.md`: source, licence and the rule to replace files whole, not edit them.
2. Read `AGENTS.md`. It names the Rust commands, the vendored skill, the `match` rule and the review step.
3. Read `.claude/settings.json`: ponytail enabled here, `target/` and `.idea/` denied for reads.
4. Run `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Expected: 32 tests passing, clippy and fmt exit 0.
5. Fresh-session check: a separate agent with no context from this session read the skill, ran the three commands and reviewed the crate against it. Result: all green, no finding the crate fails to meet. It ran as a fresh subagent, not a new interactive Claude Code session. Not run: a `/` invocation of the skill in a new interactive session.
6. `/simplify` on the task's diff: one change, `e7f8a8f`, pointing the pre-review rule at the Commands list. The vendored skill and the clippy attributes were left as they are.
7. `/code-review` (medium) on the same range. Five findings:
   - `src/main.rs:118/127`: `install-tools` exits 0 after a failed winget install. Pre-existing, from `1b7d5f2`. Not fixed here: it belongs to `rust-skeleton-and-config`.
   - `AGENTS.md` secrets line: shortened in `8591ab0`, so "any key file" is no longer stated. `.gitignore` lists only the three named files. Decide whether to restore the general wording.
   - `AGENTS.md` video rule: dropped in `8591ab0` on the user's instruction, and `.gitignore` has no video patterns.
   - `#![warn(clippy::all)]` in `src/lib.rs` and `src/main.rs`: redundant, because clippy's default already enables that group. Kept on the user's instruction.
   - `Cargo.toml` UTF-8 BOM: `cargo metadata` exits 0, so no change needed.
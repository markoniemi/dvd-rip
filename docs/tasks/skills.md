---
id: skills
status: in_progress
priority: high
kind: task
branch: task/skills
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
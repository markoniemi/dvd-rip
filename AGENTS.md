# Agent instructions

## Layout

- `src/`: the `dvdrip` library. `src/main.rs` is the CLI.
- `tests/`: integration tests and fixtures.
- `Scripts/`: legacy PowerShell, being retired (see `docs/tasks/`).

## Commands (repo root)

- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format check: `cargo fmt --check`
- Run the narrowest test first, for example `cargo test --test config`. Run the
  full suite before `in_review`. Change only the files the task names.

## Rust work

- For Rust changes, follow the `rust-best-practices` skill in
  `.claude/skills/rust-best-practices/` (vendored; see its README).
- A `match` arm holds one line or two of logic. Anything longer goes in a
  function that the arm calls, so the `match` reads as a dispatch table.

## Implementing a task

- Before a task moves to `in_review`, review the change. Run `/simplify` for
  quality and `/code-review` for correctness on the diff. Fix what they find,
  then record the outcome under `## How to review`.
- The Commands above must all pass before `in_review`.
- Secrets and local config are gitignored; keep them out of commits.
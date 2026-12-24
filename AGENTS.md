# Agent instructions

## Rust work

- For Rust changes, follow the `rust-best-practices` skill in
  `.claude/skills/rust-best-practices/` (vendored; see its README).

## Implementing a task

- Before a task moves to `in_review`, review the change. Run `/simplify` for
  quality and `/code-review` for correctness on the diff. Fix what they find,
  then record the outcome under `## How to review`.
- Rust checks must pass before `in_review`:
  `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- Never commit `config.toml`, `Scripts/config.json` or any key file. Keep video
  files out of the repo.
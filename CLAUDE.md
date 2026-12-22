# parts (Rust module, mostly data)

Catalog of real-world parts and materials (`catalog/**/*.ron`) for `engine`, embedded by the
crate. Consumed like any user's catalog.

This module follows the root `CLAUDE.md` (outside-in rule, conventions). Rules here add to it.

## Commands

- `go-task check`: must pass before every commit (fmt, clippy, tests that parse and sanity-check
  every file).

## Rules

- Every number comes from the part's datasheet or the vendor's spec page, linked in `datasheet`.
  Look it up (web search) instead of recalling it. Anything estimated or unverified is stated as
  such in `notes`.
- Model breakout boards as sold (with their regulators, level shifting and pull-ups), not bare chips,
  unless the bare chip is what a user would buy.
- One file per part; file name = `id`; add it to `files!` in `src/lib.rs`.
- Only engine `Model`s are allowed. A part that needs new behaviour waits for an engine release.

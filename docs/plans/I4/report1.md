# I4/plan1 — Report

## Result

Implemented the read-only `next` command as planned:

* `src/cli.rs` adds `run_next`: reads the backlog, finds the item with
  priority `0`, rejects a `blocked` priority `0` item, and prints compact JSON
  or the shared labeled fields with `--human`. Empty backlogs, backlogs
  without a priority `0` item, and missing/malformed files return structured
  errors on stderr with exit 1.
* `Command::Next` now dispatches to `run_next`; `transition` and `schema`
  remain stubbed. No file writes and no new dependencies.
* `tests/cli.rs` removes `next` from stub assertions, checks global `--human`
  placement via `schema`, and adds 6 tests covering `next` JSON output for
  `todo`/`doing`, human output, empty/missing priority 0, blocked priority 0,
  missing/malformed backlog errors, and read-only behavior.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (20 CLI, 6 model, 9 storage, 11 validate tests).
* `cargo run -- next` returned `I4` before backlog maintenance.
* `cargo run -- --human next` showed labeled fields.
* `cargo run -- validate` reports `{"valid":true}`.

## Challenges, surprises and deviations

* None significant. As in I3, backlog maintenance was done by hand because
  `transition` is not implemented yet (I5): I4 was moved to the archive and
  remaining backlog priorities were renumbered from 0.

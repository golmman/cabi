# I1/plan1 — Report

## Result

Implemented the shared item model and JSONL storage primitives as planned:

* `src/lib.rs` exposes `model` and `storage` modules while the binary target
  remains `src/main.rs`.
* `src/model.rs` defines `Status` (lowercase serde names, `Display`, `FromStr`)
  and `Item` with canonical field order, defaulted `tags`, and
  `deny_unknown_fields`, plus `to_json_line` / `from_json_line`.
* `src/storage.rs` provides the backlog/archive path constants, `StorageError`,
  strict JSONL reading (missing files, blank lines, malformed JSON with line
  numbers), and atomic temp-file + rename writes. `write_backlog` sorts by
  ascending priority; `write_archive` preserves order.
* `tests/model.rs` (6 tests) and `tests/storage.rs` (9 tests) cover JSON
  semantics, reading errors, canonical output, atomic overwrites, cleanup and
  backlog/archive ordering. Existing `tests/cli.rs` still passes.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (4 CLI tests, 6 model tests, 9 storage tests).
* No new dependencies; `cargo run -- --help` is unchanged.

## Challenges, surprises and deviations

* `Item::priority` is an `i64` so valid JSON with negative priorities can be
  parsed and reported by the I2 validator rather than only as malformed JSON.
* `StorageError` gained a small `Serialization` variant for `serde_json`
  serialization failures, beyond the categories listed in the plan.
* Testing `write_backlog` / `write_archive` (which use fixed relative paths)
  uses a temporary working directory guarded by a mutex so tests do not touch
  the repository's real backlog files.

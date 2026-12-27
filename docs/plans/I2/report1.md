# I2/plan1 — Report

## Result

Implemented read-only validation of the backlog and archive as planned:

* `src/lib.rs` exposes the new `validate` module.
* `src/validate.rs` defines `ValidationError` (path, optional line, message)
  with path/line `Display` formatting, `validate_files` and `validate_default`.
  Both files are read independently and all syntax and structural errors are
  collected: missing files, I/O errors, blank lines, malformed JSON, unknown
  fields, invalid statuses, id format and cross-file duplicates, non-negative
  and unique backlog priorities, required priority `0`, blocked items at
  priority `0`, status placement across files, title length (character count),
  and ascending backlog order.
* `src/cli.rs` wires `validate` to the module. Valid JSON output is compact
  `{"valid":true}`; invalid output is
  `{"valid":false,"errors":[...]}` with exit code 1 and no stderr noise.
  `--human` prints `valid` or one readable error per line with the same exit
  codes. `Cli::run` returns an exit code so validation failures do not go
  through the generic stderr error path.
* `tests/cli.rs` updates stub tests for still-stubbed commands and adds CLI
  validation tests in temporary directories. `tests/validate.rs` adds 11
  library-level tests covering each rule and cross-file error collection.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (8 CLI, 6 model, 9 storage, 11 validate tests).
* `cargo run -- validate` on the repository reports `{"valid":true}`.
* `cargo run -- validate --human` prints `valid`.
* No new dependencies.

## Challenges, surprises and deviations

* The binary target previously referenced only its local `cli` module; it now
  imports validation through the crate library (`cabi::validate`) to keep one
  shared implementation.
* Invalid status and unknown-field messages come from `serde_json` (for
  example `unknown variant ...`), still reported with file and line context.
* `Cli::run` now returns `Result<u8, String>` instead of `Result<(), String>`
  to signal validation failure with exit code 1 while keeping stdout clean.
* Backlog maintenance moved I2 to the archive and renumbered remaining
  priorities to restore a priority `0` item, since `transition` is not yet
  implemented.

# I29/plan1 — Report

## Summary

Removed the mutating `init` and `transition` subcommands so `cabi` is strictly
read-only, and documented the manual-edit workflow in `README.md` and
`AGENTS.md`.

## Changes

* `src/cli.rs`: removed `Init` and `Transition` commands, their runners,
  `InitOutput`, and imports of storage write helpers. Help now lists only
  `validate`, `next`, `read`, `list` and `schema`.
* `src/storage.rs`: removed write/init helpers (`write_items_atomic`,
  `write_backlog*`, `write_archive*`, `init_backlog_files*`) and the
  serialization error path used only by writes. Kept read helpers.
* `src/model.rs`: removed `Status` parsing and `StatusParseError`, which were
  only used by `transition`.
* `tests/cli.rs`: removed `init`/`transition` tests; added coverage that the
  removed commands are usage errors and that every remaining command leaves
  files unchanged and never creates files. Adjusted config/prefix/path tests to
  use manual fixtures.
* `tests/storage.rs`, `tests/model.rs`, `tests/docs.rs`: removed tests for
  deleted write/parse APIs, added a read-default-path test, and updated doc
  checks for the read-only command surface and manual-edit instructions.
* `README.md` and `AGENTS.md`: removed `init`/`transition` usage and documented
  manual file creation, manual status/archive/proposed-priority rules and the
  read-only CLI stance.

## Verification

* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` and `cargo run -- validate` all pass.
* `cabi --help` lists only the five read-only subcommands.
* No active docs instruct users to run `init` or `transition`.

## Deviations

* Removed storage write helpers and `Status::from_str` in addition to the CLI
  handlers because they existed only to implement `init`/`transition` and would
  otherwise be dead mutating API surface.
* Updated `tests/docs.rs` assertions from requiring `init`/`transition` tokens
  to requiring the read-only commands and absence of removed command tokens.

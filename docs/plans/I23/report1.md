# I23/plan1 — Report

## Summary

Made human-readable output the default for every command and error path, and
replaced the old global `--human` flag with a global `--json` flag for compact
JSON output.

## Changes

* `src/cli.rs`: replaced the `--human` clap flag with `--json` and derived the
  internal human mode from `!json`, so all commands keep their existing formats
  with human output as default and JSON selected by `--json`.
* Updated `README.md` and `AGENTS.md` to document human output as default,
  `--json` as the global JSON selector, and the corresponding error behavior.
* Updated `tests/cli.rs` so JSON assertions pass `--json`, default human tests
  run without a flag, and a global flag test checks `--json` before/after the
  subcommand and verifies default output differs.
* Updated `tests/docs.rs` to require `--json` and reject mentions of the
  removed `--human` flag.

## Challenges and deviations

* Many CLI tests previously relied on JSON being the default. Each assertion
  was classified as either a JSON test (now using `--json`) or a default human
  test (now running without a flag), keeping coverage of both modes.
* No behavior changes were made to the underlying human or JSON formats beyond
  swapping which one is selected by default.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 125 tests pass.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json`.

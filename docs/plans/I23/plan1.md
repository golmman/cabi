# I23/plan1 — Make human output default and add --json

## Goal

Make human-readable output the default and expose compact JSON through a
global `--json` flag.

## Steps

1. Replace the global `--human` flag in `src/cli.rs` with `--json`, keeping
   the flag global and accepting it before or after the subcommand. Derive the
   internal human-output mode from `!json`.
2. Keep each command's human/JSON formats, but swap which mode is the default:
   * `init`: created/skipped lines by default, JSON object with `--json`.
   * `validate`: `valid` or error lines by default, JSON object with `--json`.
   * `list`: table by default, JSON array with `--json`.
   * `read`, `next`, `transition`: labeled fields by default, compact JSON with
     `--json`.
   * `schema`: pretty JSON by default, compact JSON with `--json`.
   * Runtime errors: plain text on stderr by default, `{"error":"..."}` with
     `--json`.
3. Update CLI help, `README.md`, `AGENTS.md` and `tests/docs.rs` to document
   human output as default and `--json` as the JSON selector.
4. Update `tests/cli.rs` so all JSON assertions pass `--json`, default human
   tests run without a flag, and a global `--json` before/after test covers
   flag placement and default output.
5. Run formatting, lints, tests, validation and schema checks.

## Verification

* All commands default to human-readable output and support `--json` globally.
* `--human` is no longer accepted and is absent from help and docs.
* Errors are plain text by default and JSON on stderr with `--json`.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `cargo run -- validate` and schema comparison pass.

## Out of scope

Changing the shape of human output beyond the new default (handled per
command), changing the JSON data model, or changing backlog rules.

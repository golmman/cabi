# I3/plan1 — List and read commands

## Goal

Implement the read-only `list` and `read` commands with compact JSON output by
default, labeled human output via `--human`, and structured errors on stderr
with non-zero exit codes. Keep `next`, `transition` and `schema` stubbed.

## Steps

1. `src/cli.rs`:
   * Add a shared item formatter for `--human` output with labeled fields:
     `id`, `priority`, `title`, `status`, `tags` (comma-separated; empty tags
     shown as `-`).
   * Add a command-error helper: by default format errors as compact JSON
     `{"error":"<message>"}` on stderr; with `--human` print a plain readable
     message on stderr; always exit 1. Route the existing stub errors through
     the same convention so behavior is consistent.
   * `list`: read the backlog with `storage::read_backlog` (preserving file
     order); JSON mode prints a compact JSON array of all items; `--human`
     prints one labeled item block per line-group separated by a blank line
     (empty backlog prints nothing). Propagate missing/malformed file errors.
   * `read <id>`: read backlog and archive via `read_backlog` and
     `read_archive`; find the item by exact id in either file (archive
     included). JSON mode prints the compact JSON object; `--human` prints its
     labeled fields. Unknown id returns an error; missing/malformed files
     propagate their error. Read-only: no file writes.
   * Use `serde_json` serialization (no new dependencies).
2. Tests in `tests/cli.rs`:
   * Remove `list` and `read` from the still-stubbed command assertions.
   * Add temporary-directory CLI tests: `list` JSON array and human blocks
     (including empty backlog), `read` item from backlog and archive, unknown
     id JSON error on stderr with empty stdout and exit 1, missing file error
     for both commands, and `--human` plain error output.
   * Assert JSON error payloads are valid JSON with an `error` string.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (existing and new tests pass)
* `cargo run -- list` and `cargo run -- read I2` succeed on the repository
* `cargo run -- --human list` and `cargo run -- --human read I2` show labeled
  fields
* `cargo run -- read I999` exits non-zero with JSON error on stderr
* `cargo run -- validate` still reports `{"valid":true}`

## Out of scope

`next`, `transition` and `schema` behavior (I4–I6), validation rule changes,
schema generation, README/agent docs updates (I8), and backlog/archive content
changes.

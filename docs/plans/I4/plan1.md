# I4/plan1 — Next command

## Goal

Implement the read-only `next` command returning the backlog item with
priority `0`, in compact JSON by default and labeled fields with `--human`,
with structured errors and tests. Keep `transition` and `schema` stubbed.

## Steps

1. `src/cli.rs`:
   * Add `run_next(human: bool) -> Result<u8, String>`.
   * Read the backlog with `storage::read_backlog`; propagate missing or
     malformed file errors through `command_error`.
   * Find the item with `priority == 0`. If the backlog is empty or has no
     priority `0` item, return an error via `command_error` (for example
     `no item with priority 0 in backlog`).
   * Since a valid backlog never has a `blocked` item at priority `0`, reject
     that case as an error instead of printing it.
   * JSON mode prints the compact JSON item object; `--human` prints the
     shared `format_item_human` labeled fields.
   * Replace the `Command::Next` stub in `Cli::run` with `run_next(human)`.
   * Read-only: no file writes. No new dependencies.
2. Tests in `tests/cli.rs`:
   * Remove `next` from the still-stubbed command assertions; keep
     `transition` and `schema` stubbed. Adjust `human_flag_is_global` to check
     `--human` placement on a still-stubbed command or on `next` success.
   * Add temporary-directory CLI tests:
     * `next` returns the priority `0` item (both `todo` and `doing` cases)
       as a compact JSON object with exit 0.
     * `--human next` prints labeled fields using the shared formatter.
     * Empty backlog and backlog without a priority `0` item return an error
       (JSON on stderr, empty stdout, exit 1).
     * A `blocked` priority `0` item returns an error.
     * Missing/malformed backlog file propagates the error; `--human` prints a
       plain error message.
     * Running `next` does not modify either file.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (existing and new tests pass)
* `cargo run -- next` returns the repository's priority `0` item (`I4`)
* `cargo run -- --human next` shows labeled fields
* `cargo run -- validate` still reports `{"valid":true}`

## Out of scope

`transition` and `schema` behavior (I5–I6), validation rule changes, schema
generation, README/agent docs updates (I8), newer backlog items, and
backlog/archive content changes except the normal status/priority update
needed after implementation according to AGENTS.md.

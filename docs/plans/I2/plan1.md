# I2/plan1 — Validate command

## Goal

Implement read-only validation of the backlog and archive files, exposed as a
reusable library module and wired to `cabi validate`, with JSON-by-default and
human-readable output and comprehensive tests.

## Steps

1. `src/lib.rs`: add `pub mod validate;`.
2. `src/validate.rs`:
   * Define `ValidationError` (path, optional 1-based line, message) with
     `Display` formatting as `<path>` or `<path>:<line>`, followed by the
     message.
   * `validate_files(backlog_path, archive_path) -> Vec<ValidationError>` and
     `validate_default() -> Vec<ValidationError>` using `BACKLOG_PATH` and
     `ARCHIVE_PATH`.
   * Read both files independently, collecting all errors instead of stopping
     at the first one. Missing files are errors; I/O errors are reported.
   * For each file, split into lines preserving 1-based line numbers:
     reject blank lines; parse each non-blank line with
     `Item::from_json_line`, reporting malformed JSON, unknown fields and
     invalid statuses with the line number. Structured validation errors on
     parsed items:
     * `id` matches `I<digits>` with no leading zeros (`I0` allowed, `I01`
       rejected).
     * `priority` is non-negative.
     * `title` is at most 60 characters (`chars().count()`).
     * valid statuses are enforced by the model; `done` items are only in the
       archive and non-`done` items only in the backlog.
     * `blocked` items never have priority `0`.
     * ids are unique across backlog and archive (gaps allowed).
     * priorities are unique within the backlog.
   * Across the parsed backlog: if non-empty, priority `0` must exist, and
     items must be ordered by priority ascending (no later item with a smaller
     priority than its predecessor).
   * Do not modify files.
3. `src/cli.rs` / `src/main.rs`: replace the `validate` stub with the real
   command:
   * Valid files: print `{"valid":true}` (compact JSON) to stdout, exit 0.
   * Invalid files: print `{"valid":false,"errors":[...]}` to stdout with
     each error as a string, exit non-zero (1), without extra stderr noise.
   * `--human`: print `valid` or one readable error per line; same exit codes.
   * Keep all other commands stubbed.
4. Tests:
   * Update `tests/cli.rs` stub tests to use still-stubbed commands and add
     CLI validate tests running the binary in temporary directories:
     valid backlog/archive, missing file, syntax/schema errors, `--human`
     output, JSON error payload and non-zero exit.
   * Add `tests/validate.rs` using temporary directories/unique paths for
     library-level coverage of each rule: missing files, blank lines, invalid
     JSON, unknown fields, invalid status, id format and duplicate ids across
     files, negative and duplicate backlog priorities, missing priority `0`,
     blocked at priority `0`, `done` in backlog / non-done in archive, title
     length 60 vs 61, and unsorted backlog. Assert multiple errors are
     collected across both files.
   * Use only `std` plus existing dependencies, with unique temp dirs and
     cleanup.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (all existing and new tests pass)
* `cargo run -- validate` on the repository reports `{"valid":true}`
* `cargo run -- validate --human` prints readable valid output
* No new dependencies.

## Out of scope

`list`, `read`, `next`, `transition` behavior (I3–I5), schema generation (I6),
and changes to backlog/archive contents.

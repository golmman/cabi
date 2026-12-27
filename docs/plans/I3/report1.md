# I3/plan1 — Report

## Result

Implemented read-only `list` and `read` commands as planned:

* `src/cli.rs` adds a shared labeled human formatter (`id`, `priority`,
  `title`, `status`, `tags`; comma-separated tags with `-` when empty) and a
  command-error helper that emits compact `{"error":"..."}` JSON on stderr by
  default or a plain message with `--human`, always exiting 1. Existing stub
  commands use the same error convention.
* `list` reads the backlog with `storage::read_backlog`, preserving file
  order. JSON mode prints a compact array; `--human` prints labeled blocks
  separated by a blank line and nothing at all for an empty backlog.
* `read <id>` reads backlog and archive, finds an exact id in either file, and
  prints the compact JSON object or its labeled fields. Unknown ids and
  missing/malformed storage files return structured errors on stderr with no
  stdout output.
* `tests/cli.rs` removes `list`/`read` from stub assertions and adds 6 CLI
  tests covering JSON and human list output, empty backlog, reading from
  backlog and archive, unknown ids, missing-file propagation, and JSON/plain
  error formatting.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (14 CLI, 6 model, 9 storage, 11 validate tests).
* `cargo run -- list` and `cargo run -- read I2` succeed on the repository.
* `cargo run -- --human list` and `cargo run -- --human read I2` print labeled
  fields.
* `cargo run -- read I999` exits 1 with `{"error":"unknown item id: I999"}`
  on stderr.
* `cargo run -- validate` still reports `{"valid":true}`.

## Challenges, surprises and deviations

* Errors are formatted by a helper into the returned error string, so `main`
  continues to print them to stderr and exit 1 without command-specific logic.
* `read` always loads both backlog and archive, matching the plan; therefore a
  missing archive is reported even when the requested id exists in the
  backlog.
* Backlog maintenance was done by hand because `transition` is not implemented
  yet (I5): I3 was moved to the archive and remaining priorities were
  renumbered to start at 0.

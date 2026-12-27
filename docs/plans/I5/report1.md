# I5/plan1 — Report

## Result

Implemented `cabi transition <id> <status>` as planned:

* `src/cli.rs` adds `run_transition`: parses the target status, reads both
  backlog and archive before any write, locates the item across both files,
  and treats a same-status request as a successful no-op that writes nothing.
* All transitions are allowed. Entering `done` removes the item from the
  backlog and appends it to the archive; leaving `done` removes it from the
  archive and inserts it into the sorted backlog; non-`done` to non-`done`
  updates the item in place. Existing priority, title and tags are preserved,
  the backlog is written sorted via `write_backlog`, and the archive order is
  preserved via `write_archive`.
* Only files that actually change are written. Unknown ids, invalid statuses,
  and missing/malformed files return structured errors via `command_error`
  with exit 1 and leave files untouched.
* Output is the updated item as compact JSON, or the shared labeled fields
  with `--human`. `Command::Schema` remains stubbed; no new dependencies.
* `tests/cli.rs` updates the stub assertions and adds 7 CLI tests covering
  non-`done` transitions and sorting, moving to and from the archive, archive
  order preservation, same-status no-ops, human output, unknown id/invalid
  status errors, and missing/malformed file propagation.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (27 CLI, 6 model, 9 storage, 11 validate tests).
* Manual temporary-directory checks for non-`done`, to `done`, back from
  `done`, same-status no-op, unknown id, invalid status, JSON/`--human` output,
  and unchanged files on errors all matched expectations.
* Repository backlog maintenance used the new command:
  `cabi transition I5 done` moved I5 priority `0` to the archive, then the
  remaining backlog priorities `1..=3` were renumbered to `0..=2` so
  `cargo run -- validate` reports `{"valid":true}`.

## Challenges, surprises and deviations

* If an item with a non-`done` status were found in the archive and
  transitioned to `done`, removing its existing archive entry before appending
  avoids a duplicate id while preserving the rest of archive order. Normal
  valid files never hit this branch.
* When a transition touches both files, the backlog is written before the
  archive; the two atomic writes are not a single cross-file transaction,
  which matches the plan's use of the existing storage helpers.

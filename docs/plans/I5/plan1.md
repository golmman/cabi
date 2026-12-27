# I5/plan1 — Transition command with archive move

## Goal

Implement `cabi transition <id> <status>` using the existing item model and
atomic storage helpers: allow every status transition, move items between the
backlog and archive on entering/leaving `done`, keep the backlog sorted by
priority, make same-status transitions a successful no-op, and leave files
untouched on any error. Print the resulting item as compact JSON by default or
labeled fields with `--human`, with tests. Keep `schema` stubbed.

## Steps

1. `src/cli.rs`:
   * Add `run_transition(id: &str, status: &str, human: bool) -> Result<u8, String>`.
   * Parse the requested status with `Status::from_str`; on failure return a
     structured error via `command_error` without touching files.
   * Read both backlog and archive with `storage::read_backlog` and
     `storage::read_archive`, propagating errors via `command_error` before
     any write.
   * Locate the item by id across backlog and archive; if absent, return an
     error via `command_error` naming the id. Do not modify files.
   * If the item already has the requested status, treat it as a successful
     no-op: print the item and write nothing.
   * Otherwise compute the updated item (`status` replaced, all other fields
     including `priority` preserved):
     * Target `done`: remove the item from the backlog (if present), set
       status `done`, and append it to the archive preserving archive order.
       Write only the changed files using `write_backlog` (sorts by priority)
       and `write_archive` (preserves order).
     * Target non-`done`: remove the item from the archive (if present), set
       the requested status, and add it to the backlog. Write only the changed
       files using `write_backlog` (sorts by priority) and `write_archive`.
     * Non-`done` -> non-`done`: update the item in place in the backlog and
       write the backlog with `write_backlog`.
   * Do not renumber priorities or enforce validation rules during transition;
     the command allows all transitions and keeps the item's priority as-is.
   * Print the updated item as compact JSON, or `format_item_human` with
     `--human`, and return exit code 0.
   * Replace the `Command::Transition` stub in `Cli::run` with
     `run_transition(&id, &status, human)`. Leave `Command::Schema` stubbed.
     No new dependencies.
2. Tests in `tests/cli.rs`:
   * Remove `transition` from stub assertions (`commands_reach_stubs` now only
     checks `schema`); keep the missing-status usage-error check.
   * Add temporary-directory CLI tests covering:
     * `todo`/`doing`/`blocked` -> another non-`done` status updates the item
       in the backlog, preserves other fields, keeps backlog sorted by
       priority, and prints the updated item as compact JSON.
     * Non-`done` -> `done` removes the item from the backlog, appends it to
       the archive with status `done`, preserves archive order and backlog
       sorting, and prints the updated item.
     * `done` -> non-`done` removes the item from the archive, inserts it into
       the backlog sorted by priority with the new status, and prints the
       updated item.
     * Same-status transition (for example `doing` -> `doing` and `done` ->
       `done`) succeeds and leaves both files byte-for-byte unchanged.
     * `--human transition` prints the shared labeled fields.
     * Unknown id and invalid status return exit 1 with a JSON error on stderr
       and empty stdout in JSON mode, and a plain-text error in `--human` mode,
       with both files byte-for-byte unchanged.
     * Missing or malformed backlog/archive files propagate the error without
       modifying the other file.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (all existing and new tests pass)
* Manual check in a temporary directory: run `cabi transition` for a
  non-`done` status, a move to `done`, a move back from `done`, a same-status
  no-op, an unknown id, and an invalid status; confirm JSON and `--human`
  output and unchanged files on errors.
* `cargo run -- validate` still reports `{"valid":true}` after normal backlog
  maintenance.

## Out of scope

`schema` behavior (I6), README/agent docs updates (I8), audit fixes (I9),
validation rule changes, automatic priority renumbering on transition, and
backlog/archive content changes except normal status/priority maintenance
needed after implementation according to AGENTS.md.

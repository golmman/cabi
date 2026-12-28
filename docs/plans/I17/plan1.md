# I17/plan1 — Add proposed status with null priority

## Goal

Add a `proposed` status for vague ideas and stretch goals. Proposed items have
`priority: null` and live unprioritized at the end of the backlog, while all
existing statuses keep non-negative integer priorities and behavior.

## Steps

1. Update the model in `src/model.rs`:
   * Add `Status::Proposed` with display/parse support (`"proposed"`) and update
     the parse error message to list `todo, doing, blocked, proposed or done`.
     Document that proposed items have no priority and stay in the backlog.
   * Change `Item.priority` to `Option<i64>` so JSON serializes `"priority":null`
     when `None`. Update the field doc comment to say priority is a non-negative
     integer for non-proposed items (`null` for proposed items), and that `0` is
     the next item.
2. Update validation in `src/validate.rs` (reusing the config prefix logic):
   * Require proposed items to have priority `None` in both files; report a
     clear error for proposed with an integer priority.
   * Require non-proposed items (`todo`, `doing`, `blocked`, `done`) to have an
     integer priority (`Some`) and reject `null` with a clear error. Apply the
     non-negative check only to `Some(priority)`.
   * Keep proposed only in the backlog (archive allows only `done`, already
     reported).
   * For prioritized backlog items keep duplicate-priority, ascending-order and
     `blocked` not at priority `0` checks. Skip prioritized checks for proposed
     items, but treat any prioritized item after a proposed item as a sorting
     error ("backlog is not sorted ... proposed item precedes prioritized item"
     or equivalent). Proposed items' relative order is unconstrained.
   * Require a priority `0` item only when the backlog contains at least one
     prioritized item; a backlog of only proposed items (or an empty backlog)
     is valid without priority `0`.
3. Update storage and CLI behavior in `src/storage.rs` and `src/cli.rs`:
   * `write_backlog` sorts prioritized items by ascending priority and places
     proposed items (`None`) after all prioritized items, preserving the
     relative order within each group (stable sort).
   * `next` selects the backlog item with `priority == Some(0)` and still errors
     when none exists; it never returns a proposed item. Keep the blocked check.
   * `list` and `read` include proposed items unchanged. Human output prints
     `priority: null` for `None`; JSON prints `"priority":null`. Update the
     `transition` status help text and doc comments to include `proposed`.
   * `transition`:
     * transitioning to `proposed` sets `priority = None`, removes the item from
       the archive if present, updates/inserts it in the backlog, and writes the
       affected files via `write_backlog`/`write_archive`;
     * leaving `proposed` for any non-proposed status assigns
       `Some(max_prioritized_backlog_priority + 1)`, or `0` when the backlog has
       no prioritized items. Compute the maximum over the existing backlog's
       `Some` priorities before removal, then apply the existing storage rules
       (entering `done` moves it to the archive; otherwise it stays/returns to
       the sorted backlog);
     * transitions between non-proposed statuses preserve the existing priority
       and behavior; same-status transitions remain a no-op that writes nothing.
4. Update documentation and schema:
   * Regenerate `docs/schema.json` with
     `cargo run -- --human schema > docs/schema.json`; verify `Status` includes
     `proposed` and `priority` allows `null` plus non-negative integer semantics
     (adjust schemars attributes/doc comments if needed so the schema describes
     the nullable priority).
   * `README.md`: document `proposed` in the status/column list, nullable
     priority, backlog ordering/validation rules, `next`/`list`/`read` behavior
     and the `transition` priority assignment rules for entering/leaving
     `proposed`.
   * `AGENTS.md`: update the status list and validation/transition rules for
     `proposed` items with `priority: null`.
5. Add tests:
   * `tests/model.rs`: proposed serializes with `"priority":null` and roundtrips;
     `Status::Proposed` display/parse and invalid status message; unknown
     statuses still fail.
   * `tests/storage.rs`: `write_backlog` keeps prioritized items ascending and
     moves proposed items after them stably; atomic write/read roundtrip with
     `None` priority.
   * `tests/validate.rs`: valid proposed-only backlog (no priority `0`), valid
     mixed backlog (prioritized ascending with `0`, then proposed), and errors
     for proposed with integer priority, non-proposed with null priority,
     proposed in archive, prioritized after proposed, duplicate/negative/zero
     rules among prioritized items only, and blocked at priority `0`.
   * `tests/cli.rs`: `list`/`read` include proposed items in JSON
     (`"priority":null`) and `--human` (`priority: null`); `next` ignores
     proposed items and errors when only proposed items exist; `transition`
     archive-done -> proposed moves it to the backlog with null priority;
     proposed -> `todo`/`doing`/`blocked` gets `max + 1` (or `0` when no
     prioritized items exist); proposed -> `done` gets the assigned priority and
     moves to the archive; proposed -> proposed is a no-op; non-proposed
     transitions preserve priority; invalid status errors mention `proposed`.
   * `tests/docs.rs`: assert README/AGENTS document `proposed`, nullable/null
     priority and the new validation/transition rules; schema test in
     `tests/cli.rs` checks `proposed` in the status enum and that `priority`
     permits `null`.
6. Write `docs/plans/I17/report1.md` after implementation, update the backlog
   (transition `I17` to `done` and renumber priorities so `0` is next), then
   run all checks.
7. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* Existing backlog/archive files without proposed items validate and behave
  unchanged; serialized JSON still includes `priority`.
* Proposed items are valid only in the backlog with `priority: null`; all other
  items require non-negative integer priorities.
* A proposed-only backlog validates without priority `0`; mixed backlogs keep
  prioritized items sorted ascending with unique priorities and priority `0`,
  followed by proposed items in any order.
* `next` returns the priority `0` item or errors and never returns proposed;
  `list`/`read`/human output show proposed items with null priority.
* `transition` handles entering `proposed`, leaving `proposed` (assigning
  `max + 1` or `0`), `done` moves, and same-status no-ops as specified.
* `docs/schema.json` matches `cabi --human schema` and includes `proposed` and a
  nullable `priority`.
* All formatting, lint, test and validation checks pass.

## Out of scope

Automatic priority renumbering for other items, new CLI filtering/listing
options for proposed items, changing `next` semantics beyond ignoring proposed
items, config prefix changes, and release/CI items (`I18`, `I12`, `I11`).

# I17 Add proposed status with null priority

Add status `proposed` for vague ideas and stretch goals. Proposed items have
`priority: null`; together the two rules mean an item is `proposed` exactly when
its priority is `null`.

Rules:
* Status becomes `todo`, `doing`, `blocked`, `proposed`, `done`.
* `priority` is a non-negative integer or JSON `null`.
* Proposed items must have priority `null`; non-proposed items (including
  archived `done` items) must have an integer priority `>= 0`.
* Proposed items stay in the backlog because the archive only holds `done`
  items. In the backlog, prioritized items remain sorted ascending and unique as
  today, followed by proposed items in unconstrained relative order.
* Priority uniqueness, non-negativity, ascending order and the required priority
  `0` apply only to prioritized backlog items. A backlog containing only
  proposed items is valid and has no priority `0`.
* `next` still returns the priority `0` item and errors when none exists; it
  never returns a proposed item. `list` includes proposed items and `read` reads
  them normally. JSON shows `"priority":null`; human output shows
  `priority: null`.
* `transition` keeps allowing all status changes:
  * transitioning to `proposed` sets priority to `null` and moves the item into
    the backlog if it was archived;
  * leaving `proposed` for `todo`, `doing`, `blocked` or `done` assigns the next
    free priority after the maximum integer priority in the backlog (`0` if
    none exist), then applies the new status/storage rules;
  * transitions between non-proposed statuses preserve priority as today;
  * renumbering other items' priorities remains a manual step.

Schema, docs and tests:
* Regenerate `docs/schema.json` with `proposed` in `Status` and a nullable
  `priority`.
* Update README and AGENTS with the new status and validation rules.
* Cover JSONL serialization of `null` priority, validation errors (proposed with
  integer priority, non-proposed with null priority, proposed in archive,
  ordering and priority-`0` rules), CLI behavior for `list`, `next`, `read` and
  `transition`, and schema/docs tests.

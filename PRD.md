# cabi — Product Requirements

`cabi` is a minimalistic backlog item system for collaboration between humans
and AI coding agents. Humans keep the high-level overview and steer through
prompts; agents maintain the backlog and implementation notes as plain files.

## Purpose and goals

* Give humans visibility and understanding of the project's high-level
  direction.
* Give agents a session-persistent way to structure work, plan further ahead
  and communicate proposed next steps without overwhelming detail.
* Keep the backlog a small, readable ledger; detailed context lives in
  per-item files.

## Non-goals

* Detailed item descriptions, dates, assignees, dependencies and similar
  project-management fields in the backlog.
* Built-in item creation, editing, filtering or deletion commands. Agents and
  users edit the JSONL files with ordinary text/shell tools (`grep`, `sed`,
  `jq`, ...) and validate the result.
* Storing item details in the backlog files themselves.

## Intended workflow

`cabi` is a read-only CLI. All backlog and archive changes are manual file
edits followed by validation.

* The human describes goals and prompts the agent.
* The agent adds and refines backlog items by editing the backlog file.
* The agent stores detailed item context separately in `details.md` under the
  configured plans path (default `docs/plans/<itemid>/`).
* The agent validates the backlog and archive with `cabi validate` and fixes
  any reported errors.
* The human inspects the state with `cabi read`, `cabi list` and `cabi next`.
* The agent implements an item or part of it according to a plan in the item's
  directory.
* Status changes, archiving completed items and priority updates are manual
  edits to the JSONL files, followed by `cabi validate`.

## Storage and configuration

Backlog data is stored as JSON Lines, one item object per line:

* `docs/cabi_backlog.jsonl` — open items: `todo`, `doing`, `blocked`,
  `proposed`.
* `docs/cabi_archive.jsonl` — completed items: `done`.

Both files must exist as regular files; `cabi` never creates or modifies them.

An optional `docs/cabi_config.json` customizes:

```json
{
  "issue_prefix": "I",
  "backlog_path": "docs/cabi_backlog.jsonl",
  "archive_path": "docs/cabi_archive.jsonl",
  "plans_path": "docs/plans/<itemid>/"
}
```

* All fields are optional; defaults are shown above.
* `issue_prefix` is a non-empty string of ASCII letters, digits, `-` or `_`.
  Changing it does not rename existing ids; update ids by hand.
* `plans_path` is a template containing `<itemid>` exactly once; it is resolved
  for each item by replacing `<itemid>` with the item id.
* Paths are relative to the current directory unless absolute. `backlog_path`,
  `archive_path` and the selected config path must be non-empty paths with a
  non-empty filename component. `plans_path` must be non-empty and contain
  `<itemid>` exactly once. Path settings must not contain NUL bytes, and the
  backlog, archive and selected config path must not resolve to the same path
  as each other. These settings are validated without requiring files to
  exist.
* Unknown fields are rejected.
* A missing config file at the selected path is treated as an empty config with
  defaults.
* The global `--config <path>` option selects another config file (default
  `docs/cabi_config.json`).

## Item model

Each item has exactly these fields:

| field    | meaning |
| -------- | ------- |
| id       | configured prefix followed by digits with no leading zeros (`I0`, `I1`, ...); format and global uniqueness enforced across backlog and archive; sequential allocation and "never reuse" are manual workflow rules |
| priority | `0` or a positive integer for non-proposed items (`0` is next, lowest number is highest priority); prioritized backlog items have unique priorities contiguous from `0` through `n - 1`; priorities are reusable; `null` for proposed items |
| title    | short non-empty/non-blank item title, at most 60 characters |
| status   | `todo`, `doing`, `blocked`, `proposed` or `done` |
| tags     | array of strings classifying the item (milestone, type, ...); defaults to `[]` |

Sequential ids, "never reuse" and priority numbering/recycling are workflow
rules maintained by hand; validation enforces id format and global uniqueness,
not id ordering or contiguity. Archived `done` items keep historical priorities
that are exempt from ordering, uniqueness and contiguity rules, but remain
non-negative integers.

### Statuses

* `todo`: ready to be worked on.
* `doing`: in progress; may span multiple sessions and may be priority `0`.
* `blocked`: waiting on something; must never have priority `0`.
* `proposed`: vague idea or stretch goal; has `priority: null`, stays in the
  backlog after prioritized items, does not participate in priority ordering
  or uniqueness, and is never archived.
* `done`: completed; lives only in the archive and has a non-negative integer
  priority; archive priorities are historical and exempt from ordering,
  uniqueness and contiguity rules.

The item with priority `0` is always next. Do not execute a lower-priority
item ahead of it. Priorities can be renumbered by hand as needed. A
proposed-only backlog is valid without priority `0`.

## CLI

`cabi` is read-only: no command creates or modifies backlog, archive or config
files. Commands are human-readable by default; a global `--json` flag selects
compact JSON output. Global flags work before or after the subcommand.

* `validate`: check config, backlog, archive and item details files; report
  errors without modifying anything. Exits `0` when valid, `1` when invalid.
* `next`: return the priority `0` backlog item (including `doing` items, never
  proposed or blocked).
* `read <id>`: return an item from the backlog or archive by id.
* `list`: list all backlog items, including proposed items, in file order.
* `schema`: print the JSON schema for backlog items; ignores config. The
  checked-in copy is `docs/schema.json`.

Runtime errors exit `1` with a plain message on stderr (or
`{"error":"..."}` with `--json`); CLI usage errors exit `2`.

## Validation rules

`cabi validate` enforces:

* configured path/name settings are valid;
* both configured backlog and archive files exist as regular files and contain
  no blank lines;
* each line is valid JSON using only the fields `id`, `priority`, `title`,
  `status`, `tags` (`tags` defaults to `[]`);
* status is valid;
* title is non-empty/non-blank and at most 60 characters;
* ids match `<prefix><digits>` without leading zeros and are unique across
  backlog and archive; id ordering and contiguity are not enforced, and "never
  reuse" remains a manual workflow rule;
* proposed items have `priority: null`; all non-proposed items (including
  archived `done` items) have a non-negative integer priority;
* prioritized backlog items have unique priorities contiguous from `0`
  through `n - 1`, sorted ascending, and include priority `0` whenever any
  prioritized item exists; proposed items appear after prioritized items in
  unconstrained relative order; a proposed-only backlog is valid without
  priority `0`;
* archived `done` items have non-negative integer priorities that are exempt
  from ordering, uniqueness and contiguity rules;
* `done` items are only in the archive and non-`done` items only in the
  backlog;
* `blocked` items never have priority `0`;
* every backlog and archived item has a non-empty `details.md` regular file
  under the resolved configured plans path; `plan<N>.md` files are optional in
  a valid backlog state and are typically drafted in separate sessions.

Validation collects all independent config, file and item-details errors
without modifying files.

## Item directories and workflow

For each backlog and archived item, create the directory resolved from
`plans_path` (default `docs/plans/<itemid>/`) containing:

* `details.md` — non-empty item description, goals and context; required for
  every item and validated by `cabi validate`;
* implementation plans `plan<N>.md` — optional in a valid backlog state and
  typically drafted in separate sessions; at least one plan is required to
  execute an item;
* one report `report<N>.md` per implemented plan, recording challenges,
  surprises and deviations.

Sessions are short and focused: refinement (add/refine backlog items),
drafting (draft plans), execution (verify and implement at most one plan, then
write its report) or brainstorming (align on goals). Update the backlog as
needed in any session, keeping commits short and details in `docs/`.

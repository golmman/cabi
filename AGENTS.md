# AGENTS.md

Instructions for AI coding agents working on `cabi`.

## Project

`cabi` is a minimalistic backlog item system for human/AI collaboration.
The specification lives in [PRD.md](PRD.md). Notes in `docs/notes/` are the
user's and may be ignored.

## Backlog

* The backlog is stored in `docs/cabi_backlog.jsonl` and completed items in
  `docs/cabi_archive.jsonl` by default. The optional `docs/cabi_config.json`
  can override `backlog_path`, `archive_path` and `plans_path` (template
  containing `<itemid>`, default `docs/plans/<itemid>/`), alongside
  `issue_prefix`; unknown config fields are rejected. Paths are relative to the
  current directory unless absolute. `backlog_path`, `archive_path` and the
  selected config path must be non-empty paths with a non-empty filename
  component; `plans_path` must be non-empty and contain `<itemid>` exactly once;
  path settings must not contain NUL bytes and the backlog, archive and selected
  config path must not resolve to the same path as each other. Path settings are
  validated without requiring the files to exist. Select a different config file path with the global `--config <path>`
  option (default `docs/cabi_config.json`).
* Item ids use the configured prefix (default `I`) followed by digits with no
  leading zeros. Accepted prefixes are non-empty strings of ASCII letters,
  digits, `-` or `_`. Changing the prefix does not rename existing ids; update
  them by hand. Malformed or invalid config is reported by `cabi validate` and
  commands that load config (`list`, `next`, `read`); `schema` does not load
  it. `schema` does not require item details files.
* `cabi` is read-only: edit the backlog, archive and config files manually with
  ordinary tools (`grep`, `sed`, `jq`, ...); no command creates or modifies
  them.
* Maintain it with the read-only `cabi` CLI (`cargo run -- <command>` from the
  repository or an installed `cabi` binary): `validate`, `next`, `read`, `list`
  and `schema`.
* Never reuse an item id. Use the next unused id with the configured prefix
  (default `I0`, `I1`, ...). This sequential workflow rule is maintained by
  hand; the validator enforces id format and global uniqueness, not id ordering
  or contiguity.
* Keep priorities unique integers; lowest number is highest priority, `0` is
  next, and priorities can be recycled (renumber as needed). Prioritized backlog
  priorities must be contiguous from `0` through `n - 1`. Archived `done` items
  keep historical priorities exempt from ordering, uniqueness and contiguity
  rules, but still require non-negative integers.
* The priority `0` item is always next; do not execute a lower-priority item
  ahead of it.
* Status is one of `todo`, `doing`, `blocked`, `proposed`, `done`.
* Proposed items are vague ideas or stretch goals: they have `priority: null`
  (JSON `"priority":null`, human output `priority: null`), stay in the backlog,
  and form no ordered/unique priority group. Non-proposed items, including
  archived `done` items, require non-negative integer priorities. Proposed-only
  backlogs are valid without priority `0`.
* Keep items short: the backlog is a ledger, not a detailed spec. Store details
  in `docs/plans/<itemid>/` (or the configured `plans_path`).
* Validation rules include: configured path/name settings are valid, including
  rejecting a selected config path that resolves to the same path as backlog or
  archive; backlog and archive exist as regular files and contain no blank
  lines; valid JSON/JSONL using only `id`, `priority`, `title`, `status` and
  `tags` (`tags` defaults to `[]`); valid statuses; ids formatted as
  `<prefix><digits>` (default prefix `I`) without leading zeros and unique
  across backlog and archive (id ordering and contiguity are not enforced);
  titles are non-empty/non-blank and at most 60 characters; proposed items must
  have nullable priority `null` and non-proposed items an integer priority
  `>= 0`; prioritized backlog items have unique priorities contiguous from `0`
  through `n - 1`, sorted ascending, include priority `0` whenever any
  prioritized item exists, and appear before proposed items (proposed items
  have `null` priority and unconstrained relative order); archived `done` items
  keep historical priorities exempt from ordering, uniqueness and contiguity
  rules while remaining non-negative integers; `done` only in the archive and
  non-`done` only in the backlog; `blocked` items never at priority `0`; every
  backlog and archived item has a non-empty `details.md` regular file under the
  resolved configured plans path (missing, non-file or blank-only details files
  are validation errors naming the item and expected path); `plan<N>.md` files
  are optional in a valid backlog state. Validation collects all independent
  config, file and details errors without modifying files.
* Change statuses, priorities and archive membership by hand in the JSONL
  files, then run `cabi validate`. Setting an item to `proposed` sets its
  priority to `null` and keeps it in the backlog; leaving `proposed` for another
  status assigns the next free priority after the maximum integer priority in
  the backlog (`0` if none), then applies the normal status and storage rules.
  Moving an item to `done` removes it from the backlog and appends it to the
  archive; restoring an archived item removes it from the archive and adds it
  to the backlog. Transitions between non-proposed statuses preserve priority,
  title and tags. Renumber other priorities by hand as needed.
* Run `cabi validate` (or `cargo run -- validate`) after backlog edits and fix
  errors.
* Regenerate `docs/schema.json` after schema-affecting changes with
  `cabi schema > docs/schema.json` (or via `cargo run --`).

## CLI conventions

* CLI output is human-readable by default; `--json` (global, before or after
  the subcommand) selects compact JSON output.
* `--config <path>` (global, before or after the subcommand) selects the
  optional config file path; it defaults to `docs/cabi_config.json`. All
  commands that read files use the resolved configured paths; `schema` ignores
  config, and no command writes project files.
* `cabi list` human output is an aligned markdown table without tags.
* `validate` exits `0` when valid and `1` when invalid; runtime errors exit `1`
  with a plain message on stderr (or a JSON `{"error":"..."}` with `--json`);
  CLI usage errors exit `2`.

## Item directories

For each item create `docs/plans/<itemid>/` (or the configured `plans_path`)
containing:

* item details in `details.md` (for example `docs/plans/I1/details.md`),
  required for every backlog and archived item and validated by `cabi validate`
  as a non-empty regular file,
* implementation plans named `plan<N>.md`, optional in a valid backlog state
  and typically drafted in separate sessions,
* a report `report<N>.md` for each implemented plan, recording challenges,
  surprises and deviations from the plan.

An item may exist with only `details.md` before plans are drafted, while at
least one plan is required to execute a backlog item.

## Sessions

A session is one of:

* **Refinement**: add and refine backlog items.
* **Drafting**: draft one or more plans.
* **Execution**: verify a plan, implement it, then create its report.
* **Brainstorming**: align with the user on goals.

Rules:

* At most one plan may be implemented per execution session.
* Update the backlog as needed in any session.
* Keep sessions and plans short.
* Fold tests into each item's plan; keep the project clean and tested after
  every plan execution.
* After implementing and reporting a plan, mark completed items `done` by hand
  (move them to the archive), renumber remaining priorities by hand so `0` is
  next when needed, and run `cabi validate`.

## Commits

Keep commit messages short; details belong in `docs/`, not in commits, e.g.:

* `refine backlog items I6, I2`
* `draft I0/plan1`
* `execute I0/plan1`
* `brainstorm with the user about unit tests`

## Working style

* Validate the backlog with `cabi validate` after edits and fix errors.
* Prefer small, focused plans and incremental commits.
* Document behavior in `docs/` and in README usage sections.

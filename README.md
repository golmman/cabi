# cabi - Coding Agent Backlog Items

`cabi` is a minimalistic backlog system for collaboration between humans and AI
coding agents. Humans keep the high-level overview and steer through prompts;
agents maintain the backlog as plain JSONL files in `docs/`. The product
specification is in [PRD.md](PRD.md).

## How it works

The backlog lives in two files (configurable, defaults shown):

* `docs/cabi_backlog.jsonl` - open items (status `todo`, `doing`, `blocked`, `proposed`)
* `docs/cabi_archive.jsonl` - completed items (status `done`)

Each item is one JSON object per line:

| column   | meaning                                                             |
| -------- | ------------------------------------------------------------------- |
| id       | configured prefix (default `I`) followed by digits without leading zeros (`I0`, `I1`, ...); format and global uniqueness are enforced, while sequential allocation and "never reuse" are manual workflow rules |
| priority | nullable integer: non-negative for non-proposed items, `null` for proposed items; lowest number is most important, `0` is next, prioritized backlog priorities are unique and contiguous from `0` through `n - 1`, reusable |
| title    | short non-empty/non-blank item title, at most 60 characters         |
| status   | one of `todo`, `doing`, `blocked`, `proposed`, `done`               |
| tags     | list of strings classifying the item (milestone, type, ...)         |

Detailed item descriptions, plans and reports are stored separately in
`docs/plans/<itemid>/` by default (configurable via `plans_path`). Every item
requires `details.md`; `plan<N>.md` files are optional in a valid backlog state
and are typically drafted in separate sessions. The item schema is generated in
`docs/schema.json`.

## Configuration

Projects can optionally customize the item id prefix and file locations with
`docs/cabi_config.json`:

```json
{
  "issue_prefix": "I",
  "backlog_path": "docs/cabi_backlog.jsonl",
  "archive_path": "docs/cabi_archive.jsonl",
  "plans_path": "docs/plans/<itemid>/"
}
```

* `issue_prefix` defaults to `I` when the file or the field is missing, so
  existing projects need no migration. Accepted values are non-empty strings
  containing only ASCII letters, digits, `-` or `_`.
* `backlog_path` defaults to `docs/cabi_backlog.jsonl`.
* `archive_path` defaults to `docs/cabi_archive.jsonl`.
* `plans_path` is the item plans directory template and defaults to
  `docs/plans/<itemid>/`; `<itemid>` is replaced with each item's id. `cabi`
  itself does not create or modify plan files, but tooling and agents use the
  configured location.
* Paths are relative to the current directory unless absolute.
* `backlog_path`, `archive_path` and the selected config path must be non-empty
  paths with a non-empty filename component. `plans_path` must be non-empty and
  contain the `<itemid>` placeholder exactly once. Path settings must not
  contain NUL bytes, and the backlog, archive and selected config path must not
  resolve to the same path as each other. These settings are validated without
  requiring the files to exist. Item details files are not required by
  `schema`.
* Unknown fields are rejected.
* The config file itself defaults to `docs/cabi_config.json`. Select another
  location with the global `--config <path>` option (before or after the
  subcommand), for example `cabi --config config/cabi.json validate`. A missing
  config file at the selected path is treated as an empty config with defaults.
* The file is optional and hand-written; `cabi` never creates or modifies it.
* Changing the prefix does not rename existing items; update ids by hand.
* Malformed config, unknown fields, read errors, invalid prefixes and invalid
  path/name settings are reported as validation errors by `cabi validate` and
  as runtime errors by commands that load config (`list`, `next`, `read`).
  `cabi schema` does not load config and does not require item details files.

## Installation

`cabi` is installed as a single binary with Cargo and requires a Rust
toolchain.

* Primary install: `cargo install cabi`
* Development/local install from a checkout: `cargo install --path .`
* Install directly from git: `cargo install --git <repo>`
* Upgrade: rerun `cargo install cabi`
* Uninstall: `cargo uninstall cabi` or remove the binary

There is no install or uninstall script.

## Changelog

Release notes are tracked in [CHANGELOG.md](CHANGELOG.md).

## Usage

```sh
cabi validate            # check backlog and archive files, report errors
cabi next                # show the priority 0 item (never proposed)
cabi list                # list all items in the backlog
cabi read I0             # show an item from backlog or archive
cabi schema              # print the JSON schema for backlog items
cabi --config my.json validate # use a custom config file path
```

`cabi` is read-only: no command creates or modifies backlog, archive or config
files. Edit the JSONL files manually with ordinary tools (`grep`, `sed`, `jq`,
...) and run `cabi validate` afterwards.

Output is human-readable by default; add `--json` for compact JSON output. The
`--json` and `--config` flags are global and work before or after the
subcommand.

### Bootstrap a project

Create the configured backlog and archive files by hand, for example with
`mkdir -p docs && touch docs/cabi_backlog.jsonl docs/cabi_archive.jsonl` for
the default paths. `cabi` never creates or modifies these files, and the config
file `docs/cabi_config.json` is optional and hand-written.

The remaining setup is manual:

* create `AGENTS.md` with the workflow rules for agents (see
  [AGENTS.md](AGENTS.md) in this repository as an example);
* create one `docs/plans/<itemid>/` directory per item with `details.md`;
  `plan<N>.md` files are optional in a valid backlog state and can be added
  when drafting plans, and add `report<N>.md` after implementation.

### Manual backlog edits

All backlog and archive changes are manual edits to the JSONL files, followed
by `cabi validate`:

* status changes edit the `status` field of the item in place in the backlog;
* completing an item changes its status to `done` and moves its line from the
  backlog to the archive; restoring an archived item moves its line back to the
  backlog and sets a non-`done` status;
* setting an item to `proposed` sets `priority` to `null` and keeps it in the
  backlog after prioritized items;
* leaving `proposed` for another status assigns the next free priority after
  the maximum integer priority in the backlog (`0` if none), then applies the
  normal status and storage rules;
* transitions between non-proposed statuses preserve priority, title and tags;
* keep prioritized backlog items sorted ascending with unique priorities
  contiguous from `0` through `n - 1`, and priority `0` present whenever
  prioritized items exist; renumber priorities by hand as needed;
* archived `done` items keep historical priorities exempt from ordering,
  uniqueness and contiguity rules, but still require non-negative integers.

### Output and errors

* Human-readable output is written to stdout. `read` and `next` print labeled
  fields (`id`, `priority`, `title`, `status`, `tags`); an empty tag list is
  shown as `-`.
* `--json` prints compact JSON to stdout, one line per command.
* `list` prints an aligned markdown table with columns `id`, `priority`,
  `title` and `status` and no tags; an empty backlog prints nothing. With
  `--json` it prints a JSON array in file order (`[]` for an empty backlog).
* `validate` prints `valid` when the files are valid, or one
  `path:line: message` (or `path: message`) error per line. With `--json` it
  prints `{"valid":true}` or `{"valid":false,"errors":[...]}`. It exits `0`
  when valid and `1` when invalid.
* `read` searches the backlog, then the archive. `next` returns the priority
  `0` backlog item, including `doing` items; a blocked item cannot have
  priority `0`.
* `schema` prints pretty-printed JSON by default; with `--json` it prints the
  compact JSON schema. It matches `docs/schema.json` and does not read or write
  backlog, archive or config files. The schema captures the field types,
  required fields, title length limit and non-negative priority bound.
* Runtime errors (unknown id, missing or malformed files, invalid or malformed
  config, invalid id for the configured prefix, blocked priority `0`, missing
  priority `0` item, I/O errors) exit `1` with a plain message on stderr; with
  `--json` the error is `{"error":"..."}` on stderr. CLI usage errors exit `2`.

Regenerate the checked-in schema after schema-affecting changes with:

```sh
cabi schema > docs/schema.json
```

### Validation rules

`cabi validate` enforces:

* the configured path/name settings are valid (see Configuration above),
  including rejecting a selected config path that resolves to the same path as
  `backlog_path` or `archive_path`;
* both the configured backlog and archive files (defaults
  `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl`) exist as regular
  files;
* no blank lines, and each line is valid JSON using only the fields `id`,
  `priority`, `title`, `status`, `tags` (`tags` defaults to `[]`);
* valid status (`todo`, `doing`, `blocked`, `proposed`, `done`);
* title is non-empty/non-blank and at most 60 characters;
* ids have the format `<prefix><digits>` without leading zeros, using the
  configured prefix (default `I`), and are unique across backlog and archive
  (id ordering and contiguity are not enforced, and "never reuse" remains a
  manual workflow rule);
* `priority` is nullable: proposed items must have `priority: null`, while all
  non-proposed items (including archived `done` items) must have a non-negative
  integer priority;
* priorities of prioritized backlog items are unique, contiguous from `0`
  through `n - 1`, sorted ascending, and the backlog contains priority `0`
  whenever it has prioritized items; proposed items have `null` priority, stay
  in the backlog after prioritized items in unconstrained relative order, and a
  proposed-only backlog needs no priority `0`;
* archived `done` items have non-negative integer priorities that are exempt
  from ordering, uniqueness and contiguity rules;
* `done` items are only in the archive and non-`done` items only in the
  backlog, so proposed items are never archived;
* `blocked` items never have priority `0`;
* every item in the backlog and archive has a non-empty `details.md` as a
  regular file under the configured plans path (resolved by replacing
  `<itemid>` with the item id); missing, non-file or blank-only details files
  are reported with the item id and expected path; `plan<N>.md` files are
  optional in a valid backlog state.

Validation collects all independent config, backlog, archive and item-details
errors it can find without modifying files. `cabi schema` does not require item
details files.

Sequential ids from `<prefix>0` (default `I0`), "never reuse" and priority
reuse/renumbering are workflow rules maintained by hand; validation enforces id
format and global uniqueness (not id ordering or contiguity), plus priority
uniqueness, contiguity from `0` through `n - 1`, ascending order and the
priority-`0` requirements separately.

## Proposed workflow

### General flow

* The human describes their goals and prompts the agent.
* The agent adds and refines backlog items via file edits.
* The agent stores detailed backlog item descriptions, goals and context
  separately in `details.md` under the configured plans path (default
  `docs/plans/<itemid>/details.md`, for example `docs/plans/I1/details.md`).
* The agent validates the backlog and archive files with `cabi validate` and
  fixes any errors.
* The human inspects the state of the backlog with `cabi read`, `cabi list` and
  `cabi next`.
* The agent implements an item, or parts of it.
* The agent updates statuses, priorities and archive membership by editing the
  JSONL files manually, then runs `cabi validate`.

### Collaboration rules

* The AI coding agent runs in a sandbox and is encouraged to modify the sandbox
  as needed.
* The user keeps notes in `docs/notes/`; AI agents can ignore these notes
  except for the PRD.
* All code and documentation is written by AI agents.
* Humans may read and steer via prompts.
* Work is planned in a backlog maintained by agents.
* For each backlog item:
  * create the item directory resolved from `plans_path` (default
    `docs/plans/<itemid>/`) containing the required `details.md`, plans and
    reports;
  * split the backlog item into implementation plans named `plan<N>.md`;
  * items may exist with only `details.md` before plans are drafted, while at
    least one plan is required to execute a backlog item;
  * create a `report<N>.md` after each implementation, recording challenges,
    surprises and deviations from the plan.
* A session can be one of:
  * **Refinement**: add and refine backlog items.
  * **Drafting**: draft one or more plans.
  * **Execution**: verify a plan, execute it and create its report.
  * **Brainstorming**: align with the user on goals.
* At most one plan may be implemented during an execution session.
* Update the backlog as needed in any session type.
* Try to keep sessions and plans short.
* Keep commit messages short; documentation is done in `docs/`, not in commit
  messages, for example:
  * `refine backlog items I6, I2`
  * `draft <itemid>/plan(s)`
  * `execute <itemid>/plan(s)`
  * `brainstorm with the user about unit tests`

## For humans

Prompt the agent with your goals. The agent adds and refines backlog items,
drafts plans, implements them one at a time, and updates statuses by editing
the JSONL files manually. Inspect the result with `cabi list`, `cabi next` and
`cabi read`. Use `cabi validate` to check the files are consistent.

## For AI agents

See [AGENTS.md](AGENTS.md) for the collaboration workflow, session types and
rules for plans, reports, backlog maintenance and commits.

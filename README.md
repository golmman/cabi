# cabi - Coding Agent Backlog Items

`cabi` is a minimalistic backlog system for collaboration between humans and AI
coding agents. Humans keep the high-level overview and steer through prompts;
agents maintain the backlog as plain JSONL files in `docs/`.

## How it works

The backlog lives in two files:

* `docs/cabi_backlog.jsonl` - open items (status `todo`, `doing`, `blocked`, `proposed`)
* `docs/cabi_archive.jsonl` - completed items (status `done`)

Each item is one JSON object per line:

| column   | meaning                                                             |
| -------- | ------------------------------------------------------------------- |
| id       | configured prefix (default `I`) followed by an increasing integer (`I0`, `I1`, ...), unique, never reused |
| priority | nullable integer: non-negative for non-proposed items, `null` for proposed items; lowest number is most important, `0` is next, unique among prioritized items, reusable |
| title    | short item title, at most 60 characters                             |
| status   | one of `todo`, `doing`, `blocked`, `proposed`, `done`               |
| tags     | list of strings classifying the item (milestone, type, ...)         |

Detailed item descriptions, plans and reports are stored separately in
`docs/plans/<itemid>/`. The item schema is generated in `docs/schema.json`.

## Configuration

Projects can optionally customize the item id prefix with
`docs/cabi_config.json`, alongside the backlog and archive files:

```json
{"issue_prefix": "I"}
```

* `issue_prefix` defaults to `I` when the file or the field is missing, so
  existing projects need no migration.
* Accepted values are non-empty strings containing only ASCII letters, digits,
  `-` or `_`.
* Unknown fields are rejected.
* The file is optional and hand-written; `cabi init` does not create it.
* Changing the prefix does not rename existing items; update ids by hand.
* Malformed config, unknown fields, read errors and invalid prefixes are
  reported as validation errors by `cabi validate` and as runtime errors by
  commands that read backlog or archive files. `cabi init` and `cabi schema` do
  not load the config.

## Installation

`cabi` is installed as a single binary with Cargo and requires a Rust
toolchain.

* Primary install: `cargo install cabi`
* Development/local install from a checkout: `cargo install --path .`
* Install directly from git: `cargo install --git <repo>`
* Upgrade: rerun `cargo install cabi`
* Uninstall: `cargo uninstall cabi` or remove the binary

There is no install or uninstall script.

## Usage

```sh
cabi init                # create empty backlog and archive files
cabi validate            # check backlog and archive files, report errors
cabi next                # show the priority 0 item (never proposed)
cabi list                # list all items in the backlog
cabi read I0             # show an item from backlog or archive
cabi transition I0 doing # change item status; "done" moves it to the archive
cabi schema              # print the JSON schema for backlog items
```

Output is JSON by default; add `--human` for human-readable output. The
`--human` flag is global and works before or after the subcommand. All commands
except `init` and `transition` are read-only. For anything else use plain shell
tools (`grep`, `sed`, `jq`, ...) on the JSONL files.

### Bootstrap a project

Run `cabi init` in a new project to create `docs/cabi_backlog.jsonl` and
`docs/cabi_archive.jsonl` as empty files (and `docs/` if needed). It never overwrites existing backlog or archive files; existing files are reported as
skipped and left unchanged.

The remaining setup is manual:

* create `AGENTS.md` with the workflow rules for agents (see
  [AGENTS.md](AGENTS.md) in this repository as an example);
* create one `docs/plans/<itemid>/` directory per item with `details.md`,
  `plan<N>.md` and, after implementation, `report<N>.md`.

### Output and errors

* JSON output is compact and written to stdout, one line per command.
* `--human` prints labeled fields (`id`, `priority`, `title`, `status`, `tags`);
  list items are separated by blank lines, and an empty tag list is shown as
  `-`.
* `validate` prints `{"valid":true}` when the files are valid, or
  `{"valid":false,"errors":[...]}` otherwise. With `--human` it prints `valid`
  or one `path:line: message` (or `path: message`) error per line. It exits `0`
  when valid and `1` when invalid.
* `list` prints a JSON array in file order (`[]` for an empty backlog; no output
  with `--human`). `read` searches the backlog, then the archive. `next` returns
  the priority `0` backlog item, including `doing` items; a blocked item cannot
  have priority `0`.
* `transition <id> <status>` allows all status changes. Changing to the same
  status is a successful no-op that writes nothing. Entering `proposed` sets
  priority to `null` (`priority: null` in human output) and moves the item into
  the backlog if it was archived. Leaving `proposed` for a non-proposed status
  assigns the next free priority after the maximum integer priority in the
  backlog (`0` when none exist); transitioning to `done` then archives it with
  that assigned priority. Non-proposed transitions preserve priority, title
  and tags. Entering `done` removes the item from the backlog and appends it to
  the archive, preserving archive order. Leaving `done` (for a non-proposed
  status) removes the item from the archive and inserts it into the backlog
  sorted by ascending priority.
* `schema` prints the compact JSON schema by default or pretty-printed JSON with
  `--human`; it matches `docs/schema.json` and reads or writes no backlog files.
* `init` prints `{"created":[...],"skipped":[...]}` in fixed order (backlog,
  archive). With `--human` it prints `created <path>` and `skipped <path>` lines
  and prints nothing when all files already exist. It only provisions missing
  files and does not read or validate existing ones.
* Runtime errors (unknown id, missing or malformed files, invalid or malformed
  config, invalid id for the configured prefix, invalid status, blocked priority
  `0`, missing priority `0` item, I/O errors) exit `1` with
  `{"error":"..."}` on stderr. With `--human` the error is a plain message.
  CLI usage errors exit `2`.

Regenerate the checked-in schema after schema-affecting changes with:

```sh
cabi --human schema > docs/schema.json
```

### Validation rules

`cabi validate` enforces:

* both `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl` exist;
* no blank lines, and each line is valid JSON using only the fields `id`,
  `priority`, `title`, `status`, `tags` (`tags` defaults to `[]`);
* valid status (`todo`, `doing`, `blocked`, `proposed`, `done`);
* title at most 60 characters;
* ids have the format `<prefix><digits>` without leading zeros, using the
  configured prefix (default `I`), and are unique across backlog and archive
  (id ordering and contiguity are not enforced);
* `priority` is nullable: proposed items must have `priority: null`, while all
  non-proposed items (including archived `done` items) must have a non-negative
  integer priority;
* priorities of prioritized backlog items are unique, sorted ascending, and the
  backlog contains priority `0` whenever it has prioritized items; proposed
  items have `null` priority, stay in the backlog after prioritized items in
  unconstrained relative order, and a proposed-only backlog needs no priority
  `0`;
* `done` items are only in the archive and non-`done` items only in the
  backlog, so proposed items are never archived;
* `blocked` items never have priority `0`.

Sequential ids from `<prefix>0` (default `I0`) and priority reuse/renumbering
are workflow rules maintained by hand; validation enforces id format and
uniqueness (not id ordering or contiguity), plus priority uniqueness, ascending
order and the priority-`0` requirements separately.

## For humans

Prompt the agent with your goals. The agent adds and refines backlog items,
drafts plans, implements them one at a time, and updates item statuses with
`cabi`. Inspect the result with `cabi list`, `cabi next` and `cabi read`.
Use `cabi validate` to check the files are consistent.

## For AI agents

See [AGENTS.md](AGENTS.md) for the collaboration workflow, session types and
rules for plans, reports, backlog maintenance and commits.

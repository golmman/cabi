# cabi - Coding Agent Backlog Items

`cabi` is a minimalistic backlog system for collaboration between humans and AI
coding agents. Humans keep the high-level overview and steer through prompts;
agents maintain the backlog as plain JSONL files in `docs/`.

## How it works

The backlog lives in two files:

* `docs/cabi_backlog.jsonl` - open items (status `todo`, `doing`, `blocked`)
* `docs/cabi_archive.jsonl` - completed items (status `done`)

Each item is one JSON object per line:

| column   | meaning                                                             |
| -------- | ------------------------------------------------------------------- |
| id       | prefixed with `I` followed by an increasing integer (`I0`, `I1`, ...), unique, never reused |
| priority | integer, lowest number is most important, `0` is next, unique, reusable |
| title    | short item title                                                    |
| status   | one of `todo`, `doing`, `blocked`, `done`                           |
| tags     | list of strings classifying the item (milestone, type, ...)         |

Detailed item descriptions, plans and reports are stored separately in
`docs/plans/<itemid>/`.

## Usage

```sh
cabi validate            # check backlog and archive files, report errors
cabi next                # show the priority 0 item
cabi list                # list all items in the backlog
cabi read I0             # show an item from backlog or archive
cabi transition I0 doing # change item status; "done" moves it to the archive
cabi schema              # print the JSON schema for backlog items
```

Output is JSON by default; add `--human` for human-readable output. All commands
except `transition` are read-only. For anything else use plain shell tools
(`grep`, `sed`, `jq`, ...) on the JSONL files.

## For humans

Prompt the agent with your goals. The agent adds and refines backlog items,
drafts plans, implements them one at a time, and updates item statuses with
`cabi`. Inspect the result with `cabi list`, `cabi next` and `cabi read`.
Use `cabi validate` to check the files are consistent.

## For AI agents

See [AGENTS.md](AGENTS.md) for the collaboration workflow, session types and
rules for plans, reports, backlog maintenance and commits.

minimalistic backlog item system for ai coding agents.

backlog as jsonl
cli: validate, next, read, list, add, delete, update, archive
cols: priority, id, title, status, tags
non-goals: detailed issue descriptions, dates, assignees, dependencies, etc.

tech stack: rust, serde, clap, schemars

* `docs/cabi_backlog.jsonl`: holds the backlog items
* `docs/cabi_archive.jsonl`: holds the done items

* priority: integer, lowest number indicates highest priority, the item with priority 0 is the next item to be implemented


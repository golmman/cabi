# I5 Implement transition command with archive move

* `cabi transition <id> <status>`: all transitions are allowed.
* Any status -> `done` moves the item from backlog to archive.
* `done` -> any status moves the item from archive to backlog.
* JSON result by default, human-readable with `--human`.
* Tests folded into the plan.

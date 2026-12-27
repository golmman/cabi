# I5 Implement transition command with archive move

* `cabi transition <id> <status>`: all transitions are allowed.
* Any status -> `done` moves the item from backlog to archive.
* `done` -> any status moves the item from archive to backlog.
* Same status is a successful no-op; unknown id / invalid status is an error
  with non-zero exit and no file changes.
* Writes are atomic (temp file + rename); backlog stays sorted by priority.
* Output: JSON item object (or success object) by default; `--human` readable.
* Tests folded into the plan.

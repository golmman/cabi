# I2 Implement validate command

Read-only validation of backlog and archive files. Rules:

* Valid JSON / JSONL syntax.
* All specified fields present and used; no extra fields; `tags` defaults to `[]`.
* Unique ids across backlog and archive; ids sequential from `I0`.
* Unique priorities in the backlog.
* Valid status values; `done` items only in archive, non-`done` only in backlog.
* Title at most 60 chars.
* `blocked` items must never have priority 0; the next item (priority 0) must
  exist in the backlog if any non-done items exist.
* Tests folded into the plan.

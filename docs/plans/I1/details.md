# I1 Item model and JSONL backlog/archive storage

Item fields: `id`, `priority`, `title`, `status`, `tags` (default `[]`).

* Storage in `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl`.
* `id`: `I` + integer counting up from `I0`, unique, never reused.
* `priority`: unique integer, lowest is highest, `0` is next, reusable.
* `status`: `todo`, `doing`, `blocked`, `done`.
* `title`: at most 60 characters.
* No extra fields beyond the specified ones.
* Tests folded into the plan.

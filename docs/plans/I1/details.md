# I1 Item model and JSONL backlog/archive storage

Item fields: `id`, `priority`, `title`, `status`, `tags`.

* `id`: `I` + non-negative decimal integer, no leading zeros; unique across
  backlog and archive; gaps are allowed; never reused; next id = max + 1.
* `priority`: non-negative unique integer in the backlog; lowest is highest;
  `0` is next; reusable; gaps allowed.
* `status`: `todo`, `doing`, `blocked`, `done`.
* `title`: at most 60 chars.
* `tags`: array of strings; optional when reading, defaults to `[]`; canonical
  writes always include `"tags":[]`.
* No extra fields beyond the specified ones.
* Backlog file is sorted by priority ascending; archive order is free; blank
  lines are rejected.
* Missing files are an error for commands that read them; `schema` touches no
  files.
* Writes use temp file + rename. Tests folded into the plan.

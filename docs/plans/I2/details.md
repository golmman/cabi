# I2 Implement validate command

Read-only validation of both files (`docs/cabi_backlog.jsonl` and
`docs/cabi_archive.jsonl`); missing files are errors. Rules:

* Valid JSON / JSONL syntax; blank lines rejected.
* Only specified fields (`id`, `priority`, `title`, `status`, `tags`);
  `tags` may be omitted and defaults to `[]`; no extra fields.
* Ids: format `I<digits>` (no leading zeros), unique across backlog and archive,
  gaps allowed (contiguity is not required).
* Priorities: non-negative integers, unique within the backlog; if the backlog
  is non-empty, priority `0` must exist.
* `blocked` items must never have priority `0`.
* Valid status values; `done` items only in the archive, non-`done` only in the
  backlog.
* Title at most 60 chars.
* Backlog sorted by priority ascending.
* Output: JSON `{"valid":true}` or `{"valid":false,"errors":[...]}` (non-zero
  exit on errors); `--human` gives readable lines. Tests folded into the plan.

# I28 Promote PRD to root PRD.md and align specification

Promote the drafty `docs/notes/prd.md` into a proper, authoritative `PRD.md` in
the repository root.

Scope:
* Move the PRD from `docs/notes/` to `PRD.md` and turn it from a working note
  with open questions and pasted alignment answers into a clean specification.
* Fold resolved decisions into the body of the spec: configurable paths and
  prefix, `proposed` status with `null` priority, required item `details.md`
  validation, human-readable default output with `--json`, `cabi schema`,
  validation rules, and the item directory/workflow conventions.
* Reflect the 0.6.0 direction: `cabi` is a read-only CLI (`validate`, `next`,
  `read`, `list`, `schema`); agents edit the backlog and archive files manually
  and validate them. Remove `init` and `transition` from the spec.
* Remove the brainstorming questions/answers and other historical scratch
  content; keep the spec concise and user/agent oriented.
* Update references to the old PRD path in `README.md` and `AGENTS.md` (and any
  other tracked files), while leaving user notes in `docs/notes/` alone.

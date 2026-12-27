# I14 Bootstrap new projects with docs template

Installing the binary does not set up a project: new users still need
`docs/cabi_backlog.jsonl`, `docs/cabi_archive.jsonl`, plan directories and the
`AGENTS.md` workflow section.

Decide while drafting a plan between:
* a `cabi init` command that creates the two empty JSONL files (never
  overwriting existing files), and/or
* a copy-paste template in the README.

Keep the scope small; it is independent of installation.

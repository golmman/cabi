# I29 Make CLI read-only and document manual edits

Make `cabi` a strictly read-only tool and make the manual-edit workflow
explicit for users and agents.

Scope:
* Remove the `init` and `transition` subcommands, their implementation, output
  types, error paths and tests. The remaining commands are `validate`, `next`,
  `read`, `list` and `schema`; none of them writes project files.
* Keep `validate` as the enforcement mechanism for backlog/archive edits.
* Update `README.md`: remove `init`/`transition` from usage, bootstrap and
  output sections; document manual creation of backlog/archive files and
  manual status transitions/archive moves; state clearly that `cabi` is
  read-only and agents edit the JSONL files with ordinary tools before running
  `cabi validate`.
* Update `AGENTS.md`: remove `init`/`transition` from the command list and
  instructions, add an explicit "edit files manually, `cabi` is read-only"
  rule, and keep the transition semantics as manual rules (including moving
  `done` items to the archive, restoring archived items to the backlog, setting
  `proposed` priority to `null`, and assigning a free priority when leaving
  `proposed`).
* Update CLI help text and tests so they cover only the read-only commands and
  no longer expect write behavior.

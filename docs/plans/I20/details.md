# I20 Configure backlog, archive, config and plans paths

Allow projects to relocate `cabi` files and plans instead of relying on the
hard-coded `docs/` layout. Defaults keep the current behavior, so existing
projects need no migration.

Config settings (all optional, relative to the current directory unless
absolute):

* `backlog_path`: path and filename of the open backlog, default
  `docs/cabi_backlog.jsonl`.
* `archive_path`: path and filename of the archive, default
  `docs/cabi_archive.jsonl`.
* `plans_path`: item plans directory template, default
  `docs/plans/<itemid>/`; `<itemid>` is replaced with each item's id.
* The config file itself defaults to `docs/cabi_config.json`. Because a file
  cannot configure where it is discovered, support an explicit global config
  selection such as `cabi --config <path>` (defaulting to
  `docs/cabi_config.json`) so its path and filename can be customized too.
  Resolve the exact mechanism before implementation; do not silently ignore a
  non-default config location.

Config loading and commands:

* Keep the config optional with defaults when the file or fields are missing,
  keep unknown-field rejection, and keep `issue_prefix` unchanged.
* All commands that read or write project files use the resolved paths:
  `validate`, `list`, `next`, `read`, `transition` and `init`. `init` creates
  the configured backlog/archive locations and still never overwrites existing
  files.
* `cabi schema` remains independent of project config and paths.
* Centralize path resolution so commands and validation agree on defaults and
  custom locations.
* Document the new settings and defaults in `README.md` and `AGENTS.md`.

Validation of path values and required per-item `details.md` files are part of
I21.

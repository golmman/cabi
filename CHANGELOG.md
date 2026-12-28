# Changelog

All notable changes to `cabi` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.5.0] - 2026-12-28

### Changed

* Human-readable output is now the default; pass the global `--json` flag for
  compact JSON output.
* `cabi list` now prints an aligned markdown table with `id`, `priority`,
  `title` and `status` columns and no tags; `--json` still includes tags.

### Added

* Added this changelog.

### Internal

* General project review, audit and cleanup.
* Release preparation for 0.5.0.

## [0.4.0] - 2026-12-28

### Added

* Configurable paths in `docs/cabi_config.json`: `backlog_path`,
  `archive_path` and `plans_path` (with the `<itemid>` placeholder), plus the
  global `--config <path>` option. All commands use the resolved paths while
  `cabi schema` ignores config.
* Validation of configured path/name settings (non-empty paths and filenames,
  a single `<itemid>` placeholder, no NUL bytes, distinct backlog/archive
  paths).
* Validation requires a non-empty regular `details.md` for every backlog and
  archived item under the configured plans path.

## [0.3.0] - 2026-12-28

### Added

* Optional `docs/cabi_config.json` with `issue_prefix` to customize the item id
  prefix (default `I`), with config validation.
* `proposed` status with nullable priority: proposed items have
  `priority: null`, stay in the backlog without participating in priority
  ordering, and get the next free priority when leaving `proposed`.

## [0.2.0] - 2026-12-27

### Added

* `cabi init` creates empty backlog and archive files and parent directories
  without overwriting existing files.
* Documentation for installation, upgrade, uninstall and bootstrapping a
  project with `AGENTS.md` and `docs/plans/`.

## [0.1.0] - 2026-12-27

### Added

* Initial `cabi` CLI with `validate`, `next`, `read`, `list`, `transition` and
  `schema` commands.
* JSONL backlog and archive storage with item ids, priorities, titles, statuses
  and tags.
* JSON schema generation and checked-in `docs/schema.json`.

[0.5.0]: https://github.com/golmman/cabi/releases/tag/v0.5.0
[0.4.0]: https://github.com/golmman/cabi/releases/tag/v0.4.0
[0.3.0]: https://github.com/golmman/cabi/releases/tag/v0.3.0
[0.2.0]: https://github.com/golmman/cabi/releases/tag/v0.2.0
[0.1.0]: https://github.com/golmman/cabi/releases/tag/v0.1.0

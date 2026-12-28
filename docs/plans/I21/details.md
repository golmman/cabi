# I21 Validate configured paths and item details files

Validate configured path/name settings and enforce that every item has a short
`details.md` under the configured plans path.

Rules:

* Path and filename settings from config must be valid:
  * `backlog_path`, `archive_path` and the selected config path must be
    non-empty paths with a non-empty filename component.
  * `plans_path` must be a non-empty directory template containing the
    `<itemid>` placeholder exactly once.
  * Reject NUL bytes and settings that resolve backlog and archive to the same
    path; do not require files to exist just to parse config.
  * Invalid path/name settings are config errors: `validate` reports them as
    validation errors and commands that load project files report them as
    runtime errors, consistent with existing config errors.
* An item must have at least a short `<plans_path with itemid>/details.md`:
  * Check every item in the backlog and the archive.
  * `details.md` must exist as a regular file and contain non-whitespace
    content. "Short" means a concise summary; no arbitrary hard length limit is
    introduced unless clarified later.
  * Missing, non-file or blank details files are validation errors naming the
    item and expected path.
* `cabi validate` remains read-only and reports all independent backlog,
  archive, config and missing-details errors it can collect.
* `cabi init` and `cabi schema` do not require item details files.
* Update `README.md` and `AGENTS.md` validation rules and path documentation.

This item builds on the configurable paths from I20.

# I21/plan1 — Validate configured paths and item details files

## Goal

Reject invalid configured path/name settings and make `cabi validate` ensure
every item has a non-empty `details.md` in the configured plans directory.

## Steps

1. Add path/name validation for config settings:
   * Validate `backlog_path`, `archive_path`, the selected config path and
     `plans_path` as specified in `details.md`: non-empty, non-empty filename
     for files, `<itemid>` placeholder exactly once in `plans_path`, no NUL
     bytes, and no backlog/archive path collision.
   * Return clear config errors and surface them through `validate` and runtime
     commands consistently with existing malformed-config handling; ensure
     validation still checks independent backlog/archive errors.
2. Extend `cabi validate`:
   * For every item in the backlog and archive, resolve `plans_path` with the
     item id and check `<itemdir>/details.md`.
   * Report a validation error when the file is missing, is not a regular file,
     or contains only whitespace; include the item id and expected path.
   * Keep validation read-only and continue collecting other errors.
   * Do not require details files from `cabi init` or `cabi schema`.
3. Update documentation:
   * `README.md`: document config path/name validation rules and that
     `cabi validate` requires a non-empty `details.md` for every backlog and
     archived item under the configured plans path.
   * `AGENTS.md`: update validation rules and item-directory conventions to
     match configurable plans paths and required `details.md`.
4. Add tests:
   * Config tests for invalid path/name values (empty, missing filename,
     missing/duplicate `<itemid>`, NUL, backlog/archive collision) and valid
     custom paths.
   * Validation tests for present details, missing details, directory instead
     of details file, blank-only details, archived items, custom `plans_path`
     resolution and invalid path settings reported by `validate`.
   * CLI tests confirming invalid path config fails `validate` and file-reading
     commands through the existing error paths, while `init` and `schema`
     remain usable as specified.
   * Update `tests/docs.rs` for the documented validation rules.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* Valid projects with a non-empty `details.md` for every backlog and archived
  item pass `cabi validate` under default and custom paths.
* Missing, non-file or blank `details.md` files produce clear validation
  errors naming the item and path.
* Invalid path/name settings are rejected consistently by `validate` and
  commands that load project config.
* `docs/schema.json` still matches `cabi --human schema`.
* All checks and `cabi validate` pass.

## Out of scope

Validating `plan<N>.md` or `report<N>.md` filenames/content, enforcing a hard
maximum length or word count for details, auto-generating item files,
config/path discovery changes (I20), and changing backlog item/status/priority
rules.

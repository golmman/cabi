# I20/plan1 — Configure backlog, archive, config and plans paths

## Goal

Let projects configure where `cabi` finds and writes the backlog, archive,
config and item plans, with defaults matching the current `docs/` layout.

## Steps

1. Extend `Config` in `src/config.rs`:
   * Add optional string fields `backlog_path`, `archive_path` and `plans_path`
     with defaults `docs/cabi_backlog.jsonl`, `docs/cabi_archive.jsonl` and
     `docs/plans/<itemid>/`.
   * Keep `issue_prefix`, `deny_unknown_fields`, missing-file defaults and
     existing config error behavior.
   * Add a `ProjectPaths` (or equivalent) resolved from `Config` so storage,
     validation and CLI code no longer read the hard-coded path constants
     directly.
2. Make the config file location selectable:
   * Add a global `--config <path>` option defaulting to
     `docs/cabi_config.json`, and load config through that path. Verify it
     works before or after the subcommand like `--human`.
   * Ensure config path/filename errors are reported through the existing
     JSON/`--human` error path.
3. Wire resolved paths through all commands:
   * `list`, `next`, `read`, `transition` and `validate` read/write the
     configured backlog and archive paths.
   * `init` loads config and creates the configured backlog/archive paths (and
     parent directories), never overwriting existing files; it still succeeds
     with defaults when no config file exists.
   * `schema` does not load config.
   * Resolve `plans_path` by replacing `<itemid>` with the item id for future
     item-plan operations.
   * Keep relative paths relative to the current directory; absolute paths work
     as-is.
4. Update `README.md` and `AGENTS.md` with the new config fields, defaults,
   `--config` usage, and the fact that `init` uses configured paths.
5. Add tests:
   * Config unit tests for defaults, custom paths, missing fields and unknown
     fields.
   * CLI integration tests using custom `backlog_path`, `archive_path` and a
     custom config path via `--config` for `init`, `validate`, `list`, `next`,
     `read`, `transition` and error cases.
   * Verify `plans_path` resolves `<itemid>` and that defaults preserve all
     existing behavior.
   * Update `tests/docs.rs` for the new documented settings.
6. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* With no config, every path and command behaves exactly as before.
* Custom backlog/archive paths and a custom config path selected with
  `--config` work for all file-reading and file-writing commands.
* `init` creates configured files without overwriting existing ones.
* `cabi schema` works without loading config.
* `docs/schema.json` still matches `cabi --human schema`.
* All checks and `cabi validate` pass.

## Out of scope

Strict validation of path/name values and requiring per-item `details.md`
files (I21), per-item path overrides, automatic file migration or renaming,
environment-variable config selection, non-JSON config formats, and changing
item/status/priority rules.

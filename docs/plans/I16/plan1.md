# I16/plan1 — Add config file for issue id prefix

## Goal

Allow projects to configure the item id prefix through an optional
`docs/cabi_config.json`, while keeping `I` as the default and existing
projects unchanged.

## Steps

1. Add `src/config.rs` and expose it from `src/lib.rs`:
   * Constants `CONFIG_PATH = "docs/cabi_config.json"` and `DEFAULT_PREFIX = "I"`.
   * `Config { issue_prefix: String }` with serde defaults and
     `deny_unknown_fields`; deserialize only `issue_prefix` from a hand-written
     JSON object.
   * Validate `issue_prefix`: non-empty and only ASCII letters, digits, `-` or
     `_`. Return a clear `ConfigError` for missing-file (use default), I/O
     errors, invalid JSON/unknown fields and invalid prefix values.
   * `load_config()` reads `CONFIG_PATH` relative to the current directory;
     `parse_config(&str)` is testable directly. Include helpers
     `validate_id(id, prefix)` / `id_format_error(prefix)` (or equivalent)
     enforcing `<prefix><digits>` without leading zeros and update id format
     messages to name the configured prefix.
2. Wire config into commands:
   * `validate_default` / `validate_files` accept or load the configured
     prefix. Report config read/parse errors as validation errors on the config
     path; on a config error skip per-id format checks (avoid misleading
     mismatch noise) while still checking uniqueness, placement, priorities,
     titles and sorting. With a valid config, validate ids against its prefix.
   * `list`, `next`, `read` and `transition` load the config and return its
     errors through the existing JSON/`--human` runtime error path (exit `1`).
   * `read` and `transition` require the requested id to match `<prefix><digits>`
     (without leading zeros) before lookup, so a prefix change rejects old ids
     until files are updated by hand.
   * `init` and `schema` do not load or require the config.
   * Keep `Config`/validation APIs usable in library tests without changing
     cwd where practical (e.g. `validate_files_with_prefix`).
3. Update documentation and schema:
   * `README.md`: document `docs/cabi_config.json`, `{"issue_prefix":"I"}`,
     the default `I`, accepted characters, unknown-field rejection, error
     behavior, and describe `I` as the default prefix in id/validation wording.
   * `AGENTS.md`: document the config file/default and update id wording to
     say the prefix is configured, default `I`; note changing the prefix does
     not rename existing ids.
   * Update the `Item.id` doc comment in `src/model.rs` to describe the default
     prefix, then regenerate `docs/schema.json` with
     `cargo run -- --human schema > docs/schema.json`.
4. Add tests:
   * Config unit tests: missing file defaults to `I`; missing `issue_prefix`
     defaults to `I`; custom valid prefix (`T`, `BUG_`, `a-b`); invalid
     prefixes (empty, spaces, punctuation); malformed JSON and unknown fields.
   * `tests/validate.rs`: default prefix still accepts `I0`; custom prefix
     accepts `T0` and rejects `I0` as mismatched; malformed config/invalid
     prefix/read error reported as validation error on config path.
   * `tests/cli.rs`: custom prefix works for `read` and `transition`; mismatched
     id is rejected; malformed config produces runtime errors (JSON and
     `--human`) for `list`, `next`, `read`, `transition`; `validate` reports
     it; `init` and `schema` ignore malformed/missing config.
   * `tests/docs.rs`: assert README/AGENTS document `docs/cabi_config.json`,
     `issue_prefix`, the `I` default and accepted characters.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* Existing projects with no config and items `I0`, `I1`, ... validate and work
  unchanged.
* A valid `docs/cabi_config.json` with a custom prefix makes `validate`,
  `read`, `transition` and other file-reading commands use that prefix.
* Malformed config, unknown config fields or invalid prefixes fail `validate`
  as validation errors and other file-reading commands as runtime errors;
  `init` and `schema` still work without a config.
* `docs/schema.json` is regenerated and matches `cabi --human schema`.
* All checks and `cabi validate` pass.

## Out of scope

`cabi init` creating a config file, automatic id renaming/migration, settings
other than `issue_prefix`, CLI flags to override the config, and release/CI
items (`I18`, `I12`, `I11`).

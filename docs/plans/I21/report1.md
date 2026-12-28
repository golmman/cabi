# I21/plan1 report — Validate configured paths and item details files

## Summary

Implemented strict validation of configured path/name settings and required
non-empty `details.md` files for every backlog and archived item.

* `src/config.rs` now rejects empty file paths, paths without a non-empty
  filename component, NUL bytes, invalid `plans_path` templates (must contain
  `<itemid>` exactly once) and lexically colliding backlog/archive paths. The
  selected `--config` path is validated before reading and errors are reported
  as config errors. Validation does not require files to exist.
* `src/validate.rs` checks `<plans_path>/details.md` for every parsed backlog
  and archived item, reporting missing files, non-regular files, unreadable
  files and blank-only content with the item id and expected path. Details
  checks are skipped when config loading fails, while independent backlog and
  archive errors are still collected.
* Updated `README.md` and `AGENTS.md` with path validation rules, required
  details files and the fact that `init`/`schema` do not require details.
* Added config unit tests, validation tests and CLI integration tests,
  including documentation assertions.

## Challenges and surprises

* Existing non-details validation tests use `validate_files` with temporary
  backlog/archive paths; that helper keeps its explicit-file semantics without
  resolving a plans path, while `validate_default`/`validate_configured` and
  the CLI enforce item details under the configured plans directory.
* CLI tests that expected valid projects now create `details.md` fixtures for
  backlog and archived items, and the custom-plans-path test writes details
  under the configured `work/items/<itemid>/` layout.

## Deviations

* Path collision detection uses lexical normalization (`.` and `..`), not
  filesystem canonicalization, because configured files need not exist.
* On configuration errors `validate` keeps checking the fallback default
  backlog/archive without details or prefix checks, since no valid plans path
  or prefix is available.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test`
* `cargo run -- validate` -> `{"valid":true}`
* `cabi --human schema` matches `docs/schema.json`

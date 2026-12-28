# I22/plan1 report — Prepare 0.4.0 release

## Summary

Prepared crate release `0.4.0` locally after completing the `v0.4.0` items I20
(configurable paths and `--config`) and I21 (path/name and item details
validation). Bumped the crate version, refreshed the lockfile, ran the full
verification suite, committed the release changes as `d4e0aba`
(`execute I22/plan1`) and created annotated tag `v0.4.0`.

## Audit findings

* Architecture/code: module boundaries (`config`, `model`, `storage`,
  `validate`, `schema`, `cli`) are clear, `ProjectPaths` centralizes path
  resolution, and validation reuses the storage parser and id helpers. No dead
  code, clippy warnings or duplicated path logic requiring changes were found.
* Documentation drift: `AGENTS.md` listed the maintenance CLI commands without
  `init`; fixed by adding `init` to the list. README, AGENTS.md, CLI help and
  `docs/schema.json` otherwise match current config, path validation and
  required `details.md` behavior.
* Repository hygiene: every backlog and archived item has `details.md` and
  `plan1.md`; every implemented item has `report1.md`; proposed items I11 and
  I12 have plans but no reports as expected. No stale or unreferenced item
  directories or leftover files were found, and `docs/notes/` was not touched.
* Backlog/archive consistency: I20 and I21 were archived before release
  preparation; I22 was the priority `0` item.

### Remaining risks / follow-ups

* Backlog/archive collision detection uses lexical path normalization, not
  filesystem canonicalization, because configured files need not exist
  (accepted limitation documented in the I21 report).
* On config errors `validate` still checks the default fallback backlog/archive
  without prefix or details checks (accepted behavior documented in the I21
  report).
* `cabi transition` assigns `max + 1` when leaving `proposed`; a priority of
  `i64::MAX` would overflow. This is a theoretical edge case and was left as a
  possible follow-up rather than changing behavior during release preparation.
* No validation of `plan<N>.md`/`report<N>.md` files is performed, as explicitly
  out of scope for I21/I22.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all suites pass (122 tests total).
* `cargo run -- validate` — `{"valid":true}`.
* `cargo run -- --human schema` matches `docs/schema.json` (no diff).
* `cargo run -- --version` — `cabi 0.4.0`.
* `cargo package --list` — 23 expected files; excludes `docs/notes`, plans and
  backlog/archive files.
* `cargo publish --dry-run` — packaged and verified `cabi v0.4.0`, then aborted
  upload as expected.
* Release commit `d4e0aba` and annotated local tag `v0.4.0` exist; `cargo
  publish`, pushing the tag and creating the GitHub release remain for the
  user.

## Release notes (for `v0.4.0`)

* Add configurable paths in `docs/cabi_config.json`: `backlog_path`,
  `archive_path` and `plans_path` (with `<itemid>` placeholder), plus the
  global `--config <path>` option; all commands use the resolved paths while
  `schema` ignores config.
* Validate configured path/name settings (non-empty paths/filenames, single
  `<itemid>` placeholder, no NUL bytes, distinct backlog/archive paths) and
  require a non-empty regular `details.md` for every backlog and archived item
  under the configured plans path.

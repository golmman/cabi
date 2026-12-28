# I27/plan1 — Report

## Summary

Prepared crate release `0.5.0` locally. Bumped the crate version, refreshed the
lockfile, ran all checks and package dry-run, committed the release changes as
`8a0dfe6` (`execute I23-I27/plan1`) and created annotated tag `v0.5.0`.
Publishing to crates.io, pushing the tag and creating a GitHub release remain
for the user.

## Changes

* Bumped `Cargo.toml` and `Cargo.lock` from `0.4.0` to `0.5.0`; `cabi
  --version` reports `cabi 0.5.0`.
* Included `CHANGELOG.md` and updated README/AGENTS documentation for 0.5.0.
* Created annotated local tag `v0.5.0` at release commit `8a0dfe6`.
* Closed completed 0.5.0 items I23-I27 in the backlog/archive; proposed items
  I11 and I12 remain in the backlog.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 125 tests pass.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json` (no diff).
* `cargo run -- --version` — `cabi 0.5.0`.
* `cargo package --list` — 24 expected files including `CHANGELOG.md`;
  excludes `docs/notes`, plans and backlog/archive files.
* `cargo publish --dry-run` — packaged 24 files (232.1KiB, 50.4KiB compressed),
  verified `cabi v0.5.0`, then aborted upload as expected.

## Release notes (for `v0.5.0`)

* Breaking: human-readable output is now the default for all commands and
  errors; use the global `--json` flag for compact JSON output.
* `cabi list` default output is an aligned markdown table with `id`,
  `priority`, `title` and `status` columns and no tags; `--json` still includes
  tags.
* Added `CHANGELOG.md` with release history.
* General project audit/cleanup and release preparation.

## Publish handoff

* Run `cargo publish` from tag `v0.5.0` / commit `8a0dfe6` when ready.
* Push tag `v0.5.0` and create the matching GitHub release with the notes above
  if desired.

# I31/plan1 — Report

## Summary

Prepared crate release `0.6.0` locally after completing I28-I30. Bumped the
crate version, refreshed the lockfile, added the 0.6.0 changelog entry, ran all
checks and the package dry-run, committed the release changes as `ddef328`
(`execute I31/plan1`) and created annotated tag `v0.6.0`. Publishing to
crates.io, pushing the tag and creating a GitHub release remain for the user.

## Changes

* Bumped `Cargo.toml` and `Cargo.lock` from `0.5.0` to `0.6.0`; `cabi
  --version` reports `cabi 0.6.0`.
* Added the `0.6.0` section to `CHANGELOG.md` covering the breaking read-only
  CLI change (removed `init` and `transition`), the promoted root `PRD.md`,
  documentation clarity and schema constraint improvements, with a comparison
  link.
* Extended the changelog documentation test to assert `0.6.0`, `read-only` and
  `PRD.md`.
* Created annotated local tag `v0.6.0` at release commit `ddef328`.
* Closed completed 0.6.0 item I31 in the backlog/archive; proposed items I11
  and I12 remain in the backlog.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 105 tests pass.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json` (no diff).
* `cargo run -- --version` — `cabi 0.6.0`.
* `cargo package --list --allow-dirty` — 25 expected files including
  `CHANGELOG.md` and `PRD.md`; excludes `docs/notes`, plans and backlog/archive
  files.
* `cargo publish --dry-run --allow-dirty` — packaged 25 files (202.4KiB,
  47.2KiB compressed), verified `cabi v0.6.0`, then aborted upload as expected.

## Release notes (for `v0.6.0`)

* Breaking: `cabi` is now read-only. Removed the `init` and `transition`
  commands; backlog, archive and config files are edited manually with ordinary
  tools and checked with `cabi validate`.
* Promoted the specification to the root `PRD.md`, aligned with the read-only
  CLI, manual editing workflow, configurable paths, proposed status and
  validation rules.
* Clarified user-facing documentation and encoded the title length and
  non-negative priority constraints in `docs/schema.json`.
* Project audit, review, cleanup and release preparation.

## Publish handoff

* Run `cargo publish` from tag `v0.6.0` / commit `ddef328` when ready.
* Push tag `v0.6.0` and create the matching GitHub release with the notes above
  if desired.

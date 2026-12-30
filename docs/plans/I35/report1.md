# I35/plan1 — Report

## Summary

Prepared crate release `0.7.0` locally after completing I32-I34. Bumped the
crate version, refreshed the lockfile, added the 0.7.0 changelog entry and
comparison link, ran the full release verification and package dry-run,
committed the release changes as `b87508e` (`execute I35/plan1`) and created
annotated tag `v0.7.0`. Publishing to crates.io, pushing the tag and creating a
GitHub release remain for the user.

## Changes

* Bumped `Cargo.toml` and `Cargo.lock` from `0.6.0` to `0.7.0`; `cabi
  --version` reports `cabi 0.7.0`.
* Added the `0.7.0` section to `CHANGELOG.md` covering strict validation
  enforcement (priority contiguity, non-blank titles, regular backlog/archive
  files, config path collisions), the breaking warning that stricter validation
  can reject previously accepted backlogs, archive priority exemptions, updated
  PRD/documentation and audit/cleanup, with a comparison link.
* Extended the changelog documentation test to assert `0.7.0`, stricter
  validation and priority contiguity.
* Created annotated local tag `v0.7.0` at release commit `b87508e`.
* Closed completed 0.7.0 item I35 in the backlog/archive; proposed items I11
  and I12 remain in the backlog.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 117 tests pass.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json` (no diff).
* `cargo run -- --version` — `cabi 0.7.0`.
* `cargo package --list --allow-dirty` — 25 expected files including
  `CHANGELOG.md` and `PRD.md`; excludes `docs/notes`, plans and backlog/archive
  files.
* `cargo publish --dry-run --allow-dirty` — packaged 25 files (218.7KiB,
  49.6KiB compressed), verified `cabi v0.7.0`, then aborted upload as expected.

## Release notes (for `v0.7.0`)

* Breaking: stricter validation can reject previously accepted backlogs.
  Prioritized backlog priorities must be unique and contiguous from `0` through
  `n - 1`; titles must be non-empty/non-blank; backlog and archive files must
  be regular files; and the selected config path must not resolve to the same
  path as the backlog or archive.
* Archived `done` items keep historical priorities exempt from ordering,
  uniqueness and contiguity rules while remaining non-negative integers.
* Updated the PRD, README and agent instructions for strict validation and
  optional plan files.
* Project audit, review, cleanup and release preparation.

## Publish handoff

* Run `cargo publish` from tag `v0.7.0` / commit `b87508e` when ready.
* Push tag `v0.7.0` and create the matching GitHub release with the notes above
  if desired.

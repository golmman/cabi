# I35/plan1 — Prepare 0.7.0 release

## Goal

Prepare the local 0.7.0 release as described in `details.md`: bump the crate
version, update the changelog and release links, run the full release checks,
commit the release changes and create annotated tag `v0.7.0`, leaving the
actual publish and remote release steps to the user.

## Steps

1. Bump the version and refresh the lockfile:
   * Change `version` in `Cargo.toml` from `0.6.0` to `0.7.0`.
   * Refresh `Cargo.lock` so the `cabi` package version is `0.7.0`.
   * Confirm `cargo run -- --version` reports `cabi 0.7.0`.
2. Update `CHANGELOG.md`:
   * Add the `0.7.0` entry under a new `[0.7.0]` section with an appropriate
     date, covering strict validation enforcement (priority contiguity, blank
     titles, regular backlog/archive files, config path collisions), the
     updated PRD/documentation and audit/cleanup improvements.
   * Note that stricter validation can reject previously accepted backlogs.
   * Add the comparison link for `0.7.0` (`v0.6.0...v0.7.0`) alongside the
     existing release links.
   * Update `tests/docs.rs` only if needed so its changelog/documentation
     assertions reflect the new release.
3. Run release verification:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * Confirm `docs/schema.json` matches `cargo run -- schema` output.
   * Inspect package contents/exclusions with `cargo package --list` and run
     `cargo publish --dry-run`.
4. Commit the release changes and create annotated tag `v0.7.0`.
   Do not run `cargo publish`, push the tag or create a GitHub release.
5. Write `docs/plans/I35/report1.md` with the release notes summary,
   verification results and clear publish/remote handoff steps for the user.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` all report `0.7.0`.
* `CHANGELOG.md` has the 0.7.0 entry, breaking-change warning and comparison
  link.
* Formatting, clippy, tests, backlog validation, schema comparison, package
  contents check and `cargo publish --dry-run` all pass.
* Release changes are committed and annotated tag `v0.7.0` exists locally.
* `report1.md` records release notes and publish handoff, with no publish,
  tag push or GitHub release performed.

## Out of scope

Running `cargo publish`, pushing tags or branches, creating a GitHub release
and implementing the proposed release/CI workflow items.

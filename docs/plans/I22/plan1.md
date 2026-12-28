# I22/plan1 — Prepare 0.4.0 release

## Goal

Prepare crate release `0.4.0` for the completed `v0.4.0` features from I20 and
I21, leaving publishing to the user.

## Steps

1. Confirm I20 and I21 are done and the tree is clean.
2. Bump the crate version from `0.3.0` to `0.4.0` in `Cargo.toml` and refresh
   `Cargo.lock`; confirm `cabi --version` reports `0.4.0`.
3. Verify:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * `cargo run -- --human schema` matches `docs/schema.json`
   * `cargo package --list` excludes notes, plans and backlog/archive files
   * `cargo publish --dry-run`
4. Commit the release changes and create annotated tag `v0.4.0`.
5. Write `docs/plans/I22/report1.md` with the checks, local tag/commit and
   short release notes covering configurable paths and path/details
   validation.
6. Transition `I22` to `done` and update backlog priorities as needed; do not
   run `cargo publish`, push tags or create the GitHub release. The user does
   those separately.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` report `0.4.0`.
* All formatting, lint, test, validation, schema, package-list and dry-run
  checks pass.
* Release commit and local annotated tag `v0.4.0` exist.
* `docs/plans/I22/report1.md` contains the release notes and verification
  summary.
* Backlog validates after status and priority updates.
* Closing the item does not require `cargo publish` or publishing credentials.

## Out of scope

Feature or CLI behavior changes, schema changes, `cargo publish`, pushing tags
or creating a GitHub release (user actions), a separate changelog, CI setup
(I12) and cargo-dist release assets (I11).

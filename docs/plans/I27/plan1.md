# I27/plan1 — Prepare 0.5.0 release

## Goal

Prepare crate release `0.5.0` locally, leaving publishing to the user.

## Steps

1. Confirm I23-I26 are complete and the tree is consistent.
2. Bump the crate version from `0.4.0` to `0.5.0` in `Cargo.toml` and refresh
   `Cargo.lock`; confirm `cabi --version` reports `0.5.0`.
3. Verify:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * `cargo run -- schema` matches `docs/schema.json`
   * `cargo package --list` excludes notes, plans and backlog/archive files
   * `cargo publish --dry-run`
4. Commit the release changes and create annotated tag `v0.5.0`.
5. Write `docs/plans/I27/report1.md` with verification, release notes and the
   publish handoff; close completed 0.5.0 items in the backlog/archive.
6. Do not run `cargo publish`, push tags or create a GitHub release; the user
   does those separately.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` report `0.5.0`.
* All formatting, lint, test, validation, schema, package-list and dry-run
  checks pass.
* Annotated local tag `v0.5.0` exists at the release commit.
* Backlog validates after status/priority updates.

## Out of scope

Actual crates.io publishing, pushing tags, creating GitHub releases, CI setup
(I12), cargo-dist setup (I11) and unrelated feature changes.

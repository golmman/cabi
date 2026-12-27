# I15/plan1 — Prepare and publish 0.2.0

## Goal

Release the `cabi init` feature and install documentation added after 0.1.0 as
version 0.2.0, leaving the repository and package ready for publication.

## Steps

1. Bump `version` in `Cargo.toml` from `0.1.0` to `0.2.0` and refresh
   `Cargo.lock` via Cargo.
2. Keep crates.io metadata and schema unchanged; confirm `cabi --version`
   reports `0.2.0`.
3. Verify:
   * `cargo fmt --check`
   * `cargo clippy --all-targets --all-features -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * `cargo package --list` (no notes, plans or backlog/archive files)
   * `cargo publish --dry-run`
4. Commit the release changes and create annotated tag `v0.2.0`.
5. Publish to crates.io and push the tag / create GitHub release `v0.2.0` when
   credentials are available; otherwise record the blocker. Release notes
   cover `cabi init` and the new installation documentation.
6. Write `docs/plans/I15/report1.md`, update the backlog and validate.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` report `0.2.0`.
* All formatting, lint, test and validation checks pass.
* `cargo publish --dry-run` verifies the packaged crate.
* Local annotated tag `v0.2.0` points at the release commit.
* Backlog validates and the pending publish is clearly recorded.

## Out of scope

Changing CLI behavior or validation rules, schema changes, a separate
changelog, cargo-dist automation (I11) and CI setup (I12).

# I18/plan1 — Prepare 0.3.0 cargo publish

## Goal

Release the completed `v0.3.0` features from `I16` (configurable id prefix) and
`I17` (`proposed` status with nullable priority) as crate version `0.3.0`.

## Steps

1. Confirm `I16` and `I17` are done and the tree is clean.
2. Bump the crate version from `0.2.0` to `0.3.0` in `Cargo.toml` and refresh
   `Cargo.lock`; confirm `cabi --version` reports `0.3.0`.
3. Verify:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * `cargo run -- --human schema` matches `docs/schema.json`
   * `cargo package --list` excludes notes, plans and backlog/archive files
   * `cargo publish --dry-run`
4. Commit the release changes and create annotated tag `v0.3.0`.
5. Publish to crates.io, push the tag and create the matching GitHub release
   with short release notes covering `docs/cabi_config.json`/`issue_prefix` and
   the `proposed` status with null priority. If credentials are unavailable,
   record the blocker and leave the item blocked with clear next steps.
6. Write `docs/plans/I18/report1.md`, update the backlog status and validate.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` report `0.3.0`.
* All formatting, lint, test, validation, package-list and dry-run checks pass.
* Local annotated tag `v0.3.0` points at the release commit, or the missing
  credentials/blocker is recorded in the report.
* Backlog validates after status and priority updates.

## Out of scope

Feature or CLI behavior changes, schema changes, a separate changelog, CI setup
(`I12`) and cargo-dist release assets (`I11`).

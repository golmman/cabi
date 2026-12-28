# I22/plan1 — Prepare 0.4.0 release

## Goal

Prepare crate release `0.4.0` for the completed `v0.4.0` features from I20 and
I21, leaving publishing to the user.

## Steps

1. Confirm I20 and I21 are done and the tree is clean.
2. Perform an architecture/code/docs audit/review against the PRD and current
   behavior:
   * Review architecture and code quality: dead code, duplicated paths, error
     handling, storage/validation consistency and test coverage.
   * Review documentation for drift: README, AGENTS.md, CLI help, schema,
     validation rules, item `details.md` and plan/report coverage.
   * Check repository hygiene and backlog/archive consistency, including tags
     and leftover files; do not touch `docs/notes/`.
   * Fix small issues found with focused tests and record all findings,
     follow-ups or accepted risks in the report before tagging.
3. Bump the crate version from `0.3.0` to `0.4.0` in `Cargo.toml` and refresh
   `Cargo.lock`; confirm `cabi --version` reports `0.4.0`.
4. Verify:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo run -- validate`
   * `cargo run -- --human schema` matches `docs/schema.json`
   * `cargo package --list` excludes notes, plans and backlog/archive files
   * `cargo publish --dry-run`
5. Commit the release changes and create annotated tag `v0.4.0`.
6. Write `docs/plans/I22/report1.md` with the audit findings, checks, local
   tag/commit and short release notes covering configurable paths and
   path/details validation.
7. Transition `I22` to `done` and update backlog priorities as needed; do not
   run `cargo publish`, push tags or create the GitHub release. The user does
   those separately.

## Verification

* `Cargo.toml`, `Cargo.lock` and `cabi --version` report `0.4.0`.
* All formatting, lint, test, validation, schema, package-list and dry-run
  checks pass.
* Release commit and local annotated tag `v0.4.0` exist.
* `docs/plans/I22/report1.md` contains the audit findings, release notes and
  verification summary.
* Backlog validates after status and priority updates.
* Closing the item does not require `cargo publish` or publishing credentials.

## Out of scope

Feature or CLI behavior changes, schema changes, `cargo publish`, pushing tags
or creating a GitHub release (user actions), a separate changelog, CI setup
(I12) and cargo-dist release assets (I11).

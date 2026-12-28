# I22 Prepare 0.4.0 release

Prepare release `0.4.0` after the `v0.4.0` items I20 (configurable backlog,
archive, config and plans paths) and I21 (path/name validation and required
item `details.md` files) are done.

Scope:
* Perform an architecture, code and documentation audit/review before the
  release: check code quality and structure, tests and coverage, validation
  rules, CLI behavior, schema, README/AGENTS and collaboration rules, item
  plans/reports and stale files. Fix small issues found and record findings,
  remaining risks or follow-up items in the report.
* Bump the crate version from `0.3.0` to `0.4.0` in `Cargo.toml` and refresh
  `Cargo.lock`.
* Verify formatting, lints, tests, backlog validation, schema, package contents
  and `cargo publish --dry-run`.
* Commit the release changes, create annotated tag `v0.4.0`, and write short
  release notes for the user (covering configurable paths and path/details
  validation).

The user performs `cargo publish` themselves; it is not an acceptance
criterion and the item can be closed after the local release preparation is
complete. Pushing the tag or creating a GitHub release is also done by the
user unless credentials are available and already part of the workflow.
Keep the item proposed until I20 and I21 are implemented, then prioritize it.

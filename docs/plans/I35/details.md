# I35 Prepare 0.7.0 release

Prepare the local 0.7.0 release after I32-I34 are complete; the user performs
the actual publish and remote release steps.

Scope:
* Bump the crate version from `0.6.0` to `0.7.0` in `Cargo.toml` and refresh
  `Cargo.lock`; confirm `cabi --version` reports `0.7.0`.
* Add the 0.7.0 entry to `CHANGELOG.md` covering strict validation
  enforcement (priority contiguity, blank titles, regular backlog/archive
  files, config path collisions), the updated PRD and documentation, and
  audit/cleanup improvements. Note that stricter validation can reject
  previously accepted backlogs. Add comparison/release links.
* Verify formatting, lints, tests, backlog validation, schema match, package
  contents/exclusions, and `cargo publish --dry-run`.
* Commit release changes, create annotated tag `v0.7.0`, and write the report
  with release notes and publish handoff for the user.
* Do not run `cargo publish`, push tags or create a GitHub release.

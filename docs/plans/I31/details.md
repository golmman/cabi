# I31 Prepare 0.6.0 release

Prepare the local 0.6.0 release after I28-I30 are complete; the user performs
the actual publish and remote release steps.

Scope:
* Bump the crate version from `0.5.0` to `0.6.0` in `Cargo.toml` and refresh
  `Cargo.lock`; confirm `cabi --version` reports `0.6.0`.
* Add the 0.6.0 entry to `CHANGELOG.md` covering the breaking read-only CLI
  change (removal of `init` and `transition`), the promoted root `PRD.md`, and
  documentation/audit improvements, with comparison/release links.
* Verify formatting, lints, tests, backlog validation, schema match, package
  contents/exclusions, and `cargo publish --dry-run`.
* Commit the release changes, create annotated tag `v0.6.0`, and write the
  report with release notes and publish handoff for the user.

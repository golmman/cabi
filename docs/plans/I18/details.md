# I18 Prepare 0.3.0 cargo publish

Prepare and publish release `0.3.0` after the `v0.3.0` items I16 (config file
with issue id prefix) and I17 (proposed status with null priority) are done.

Scope:
* Bump the crate version from `0.2.0` to `0.3.0` in `Cargo.toml` and refresh
  `Cargo.lock`.
* Verify formatting, lints, tests, backlog validation, package contents and
  `cargo publish --dry-run`.
* Commit the release changes, create annotated tag `v0.3.0`, publish to
  crates.io and create the matching GitHub release with short release notes
  covering the config file and `proposed` status.

Release notes live in the GitHub release; no separate changelog. Publishing
and pushing require host credentials if they are unavailable in the sandbox.
Start only after I16 and I17 are implemented.

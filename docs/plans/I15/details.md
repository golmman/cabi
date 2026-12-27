# I15 Publish 0.2.0 crate to crates.io

Since 0.1.0 the crate gained `cabi init` (I14) and installation, upgrade and
uninstall documentation (I13). Publish these user-facing changes as 0.2.0:

* Bump the crate version from `0.1.0` to `0.2.0`.
* Verify formatting, lints, tests, backlog validation and packaging.
* Commit the release commit, create annotated tag `v0.2.0`, publish to
  crates.io and create the matching GitHub release with short release notes.

Release notes live in the GitHub release (no separate changelog, per I10).
Publishing and pushing require host credentials unavailable in the sandbox.

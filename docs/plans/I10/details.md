# I10 Publish 0.1.0 crate to crates.io

Make `cargo install cabi` the supported install path for now; users are assumed
to have a Rust toolchain. No prebuilt binaries or install scripts are required
for this item.

Scope:
* Add crate metadata to `Cargo.toml`: `description`, `repository`, `readme`,
  `keywords`, `categories` (license and version `0.1.0` are already set).
* Review `cargo package --list`, run `cargo publish --dry-run`, then publish.
* Tag the release `v0.1.0` and create a matching GitHub release.

Decisions:
* The crate name `cabi` is free on crates.io (checked 2026-12-27).
* Release notes live in the GitHub release; no separate changelog for 0.1.0.

Non-goals:
* Prebuilt binaries and install scripts: deferred in I11.

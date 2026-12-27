# I10/plan1 — Publish 0.1.0 crate to crates.io

## Goal

Make `cargo install cabi` the supported install path for 0.1.0 by completing
the crates.io metadata, verifying the packaged crate, publishing it, and
creating the matching `v0.1.0` tag and GitHub release.

## Steps

1. Crate metadata in `Cargo.toml`:
   * Add `description`, `repository` (`https://github.com/golmman/cabi`),
     `readme = "README.md"`, `keywords` and `categories`.
   * Keep `name = "cabi"`, `version = "0.1.0"`, `edition = "2024"` and
     `license = "GPL-3.0-only"` unchanged.
2. Add a small `tests/docs.rs` check that `Cargo.toml` contains the required
   crates.io metadata (`description`, `repository`, `readme`, `keywords`,
   `categories`) so the release metadata stays covered by `cargo test`.
   Leave installation documentation changes to I13.
3. Verify the package contents and build:
   * `cargo fmt --check`
   * `cargo clippy --all-targets -- -D warnings`
   * `cargo test`
   * `cargo package --list` and confirm only expected files are included
     (source, tests, README, license, Cargo metadata; no `docs/` notes/plans
     unless intended).
   * `cargo publish --dry-run`.
4. Publish 0.1.0:
   * `cargo publish` with the available crates.io credentials.
   * Confirm `cargo install cabi --version 0.1.0` from crates.io succeeds or
     report the actual published version availability.
5. Release on GitHub:
   * Create annotated tag `v0.1.0` and push it.
   * Create GitHub release `v0.1.0` with short release notes covering the
     initial CLI (`validate`, `next`, `list`, `read`, `transition`, `schema`).
6. Write `docs/plans/I10/report1.md` recording commands, package contents,
   publish result, release URLs and any deviations, then transition `I10` to
   `done` and validate the backlog.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test`
* `cargo package --list`
* `cargo publish --dry-run`
* `cargo run -- validate` reports `{"valid":true}` after backlog maintenance
* Tag `v0.1.0` and GitHub release exist and point at the published commit.

## Out of scope

Prebuilt binaries, install/uninstall scripts, cargo-dist (deferred to I11),
a separate changelog file, version bumps beyond 0.1.0, and changes to CLI
behavior or validation rules.

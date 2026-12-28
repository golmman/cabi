# I11/plan1 — Set up cargo-dist release workflow

## Goal

Provide a tag-triggered GitHub Actions release workflow that builds prebuilt
`cabi` binaries for users without a Rust toolchain, without maintaining custom
release scripts by hand.

## Steps

1. Confirm `I11` is being picked up and choose cargo-dist for the generated
   release workflow and artifacts.
2. Add minimal cargo-dist configuration (target matrix, archive/checksum and
   install-script generation) and generate the GitHub Actions release workflow.
3. Keep asset naming compatible with `cargo-binstall` and avoid a hand-written
   uninstall script; document any generated artifacts in `README.md` while
   keeping `cargo install cabi` as the primary install path.
4. Verify the generated workflow configuration, run the full local checks and
   confirm no crate/package content is unintentionally expanded.
5. Write `docs/plans/I11/report1.md`, transition `I11` and update the backlog
   priorities as needed.

## Verification

* Generated workflow is triggered by version tags and targets the configured
  platforms.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
  and `cargo run -- validate` pass.
* README install documentation matches the produced artifacts.

## Out of scope

Publishing a release, changing CLI or backlog behavior, code signing and
notarization, package-manager formulae beyond cargo-dist defaults, and
hand-written install or uninstall scripts.

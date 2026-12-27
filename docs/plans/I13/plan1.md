# I13/plan1 — Document install, upgrade and uninstall

## Goal

Document how to install, upgrade and uninstall `cabi` in `README.md`, and keep
the documented instructions covered by `cargo test`.

## Steps

1. Add an `## Installation` section to `README.md` (before `## Usage`) covering:
   * Primary install: `cargo install cabi` (requires a Rust toolchain).
   * Development/local installs: `cargo install --path .` and
     `cargo install --git <repo>`.
   * Upgrade: rerun `cargo install cabi`.
   * Uninstall: `cargo uninstall cabi` or remove the binary; note that there is
     no install or uninstall script.
2. Extend `tests/docs.rs` with a test that reads `README.md` and asserts the
   installation section and the documented commands (`cargo install cabi`,
   `cargo install --path .`, `cargo install --git`, `cargo uninstall cabi`) are
   present.
3. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
   `cargo test`.

## Verification

* `README.md` has an Installation section documenting install, local/dev
  install, upgrade and uninstall.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass.
* `cargo run -- validate` still reports `{"valid":true}`.

## Out of scope

Code or CLI behavior changes, release automation (I11) and project bootstrapping
(I14).

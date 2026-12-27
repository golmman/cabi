# I12/plan1 — Add CI workflow for fmt, clippy and tests

## Goal

Add a minimal GitHub Actions workflow that checks formatting, lints and tests on
pushes and pull requests, and keep the workflow covered by `cargo test`.

## Steps

1. Add `.github/workflows/ci.yml`:
   * Trigger on `push` and `pull_request`.
   * Single job on `ubuntu-latest` with the stable Rust toolchain
     (`dtolnay/rust-toolchain@stable`).
   * Steps: checkout, toolchain setup, then
     * `cargo fmt --check`
     * `cargo clippy --all-targets -- -D warnings`
     * `cargo test`
   * No OS matrix and no caching.
2. Extend `tests/docs.rs` with a test that reads
   `.github/workflows/ci.yml` and asserts it contains the `push` and
   `pull_request` triggers and the three commands above, so the CI checks stay
   covered by `cargo test`.
3. Run local verification with the same commands as CI, including
   `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
   `cargo test`.

## Verification

* `.github/workflows/ci.yml` exists and defines the three required steps.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass locally.
* `cargo run -- validate` still reports `{"valid":true}`.

## Out of scope

Code or CLI behavior changes, additional CI jobs, OS matrices, caching,
release automation (deferred to I11) and schema-diff checks (`cargo test`
already compares generated output with `docs/schema.json`).

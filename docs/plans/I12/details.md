# I12 Add CI workflow for fmt, clippy and tests

Add a small GitHub Actions workflow running on push and pull requests:
* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test`

Keep it minimal: stable Rust toolchain, no OS matrix, no caching unless trivial.
Optionally check that `cabi --human schema` still matches `docs/schema.json`.

No changes to code or CLI behavior.

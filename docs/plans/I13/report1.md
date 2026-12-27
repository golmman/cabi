# I13/plan1 report — Document install, upgrade and uninstall

## Summary

Added an `## Installation` section to `README.md` before `## Usage` documenting
the primary `cargo install cabi` install, local (`cargo install --path .`) and
git (`cargo install --git <repo>`) installs, the upgrade command, uninstall
options and the absence of install/uninstall scripts.

Extended `tests/docs.rs` with `readme_documents_installation_upgrade_and_uninstall`
to keep the section and commands covered by `cargo test`.

## Challenges and deviations

No deviations from the plan. `cargo fmt` reformatted the new assertion in
`tests/docs.rs`; no behavioral changes.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` — all suites pass, including the new docs test.
* `cargo run -- validate` — `{"valid":true}`.

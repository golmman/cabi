# I25/plan1 — Report

## Summary

Added `CHANGELOG.md` in Keep a Changelog style with entries for 0.5.0 through
0.1.0, linked it from `README.md`, and added documentation test coverage.

## Changes

* Added `CHANGELOG.md` documenting the 0.5.0 output-default/markdown-table
  changes plus audit/release preparation, and concise entries for 0.4.0,
  0.3.0, 0.2.0 and 0.1.0 reconstructed from existing plans and reports.
* Added a `Changelog` section to `README.md` linking to `CHANGELOG.md`.
* Added a `tests/docs.rs` test asserting the changelog covers all releases and
  the 0.5.0 CLI/list changes.

## Challenges and deviations

* Earlier releases had no changelog, so their entries were reconstructed from
  `docs/plans/` reports and release notes without changing historical facts.
* `CHANGELOG.md` is included automatically in the published crate by Cargo;
  an attempted `package.changelog` manifest key produced an unused-key warning
  and was removed during the audit.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 125 tests pass.
* `cargo run -- validate` — `valid`.

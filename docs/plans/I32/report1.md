# I32/plan1 — Report

## Summary

Implemented strict validation rules for prioritized backlog contiguity, blank
titles, non-regular backlog/archive files and config path collisions, updated
the item schema and added focused tests. Validation remains read-only and
collects independent errors.

## Changes

* `src/validate.rs`:
  * Reject empty or whitespace-only titles while preserving the 60-character
    limit.
  * Require non-negative prioritized backlog priorities to be contiguous from
    `0` through `n - 1`, reporting missing and unexpected priorities separately
    from duplicate, sorting and missing-zero checks. Proposed items and archived
    items remain exempt.
  * Report backlog/archive paths that exist but are not regular files as
    validation errors while preserving the missing-file error.
* `src/config.rs`:
  * Reject the selected config path resolving to the same normalized path as
    `backlog_path` or `archive_path`, including defaults when the config file
    is missing.
* `src/model.rs` and `docs/schema.json`:
  * Added the non-empty title constraint (`minLength: 1`) alongside
    `maxLength: 60` and regenerated the checked-in schema.
* Tests:
  * Updated existing gap/sorting fixtures for the new contiguity rule.
  * Added coverage for priority gaps, contiguous and proposed-only backlogs,
    archive priority exemptions, blank titles, non-regular files, config path
    collisions (including normalized relative paths and custom `--config`),
    schema title bounds and independent error collection.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all tests passed.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json`.

## Surprises and deviations

* No deviations from the plan. Contiguity errors also list unexpected
  out-of-range priorities for clearer diagnostics when the priority set has
  gaps beyond `n - 1`.

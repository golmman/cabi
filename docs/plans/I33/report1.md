# I33/plan1 — Report

## Summary

Aligned `PRD.md`, `AGENTS.md`, `README.md` and the documentation tests with the
strict 0.7.0 validation rules and the optional-plan workflow.

## Changes

* `PRD.md`:
  * Documented contiguous prioritized backlog priorities (`0` through
    `n - 1`), archive priority exemptions, non-empty/non-blank titles,
    regular backlog/archive files and config path collisions.
  * Clarified that ids enforce format and global uniqueness only, while
    sequential allocation and "never reuse" remain manual workflow rules.
  * Clarified that `details.md` is required for every item while
    `plan<N>.md` files are optional in a valid backlog state and drafted in
    separate sessions.
* `AGENTS.md`:
  * Updated backlog, manual-editing and validation guidance for priority
    contiguity, archive exemptions, blank titles, regular files, config path
    collisions and id limitations.
  * Clarified that items may exist with only `details.md` before plans are
    drafted, while at least one plan is required to execute an item.
* `README.md`:
  * Updated the item model, configuration, bootstrap, manual-edit, validation
    and collaboration sections with the same enforced-versus-manual rules and
    optional-plan workflow.
* `tests/docs.rs`:
  * Added a focused, case-insensitive documentation test covering priority
    contiguity, archive exemptions, non-blank titles, regular files, config
    path collisions, id limits and optional plan files without brittle prose
    matching.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all tests passed.
* `cargo run -- validate` — `valid`.

## Surprises and deviations

* No deviations from the plan.

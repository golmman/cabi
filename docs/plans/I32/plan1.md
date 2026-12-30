# I32/plan1 — Enforce strict validation rules

## Goal

Tighten config, file, item and schema validation as described in
`details.md`, keeping `cabi validate` read-only and collecting all independent
errors.

## Steps

1. Tighten item and priority validation in `src/validate.rs`:
   * Reject titles that are empty or whitespace-only while keeping the
     60-character maximum.
   * Require prioritized backlog priorities to be contiguous from `0` through
     `n - 1`, in addition to existing uniqueness, ascending-order and
     priority-`0` checks. Exclude proposed items and keep proposed-only
     backlogs valid.
   * Do not apply priority ordering, uniqueness or contiguity rules to archived
     items; keep their existing non-negative integer requirement.
   * Keep id validation limited to format and global uniqueness; do not require
     `plan<N>.md` files or change `details.md` requirements.
2. Improve file and config path validation:
   * In `parse_file`, report backlog/archive paths that exist but are not
     regular files as validation errors instead of generic I/O errors, while
     preserving the missing-file error.
   * Reject a selected config path that resolves to the same path as the
     configured backlog or archive path, alongside the existing backlog/archive
     collision check. Use the existing lexical normalization approach so files
     need not exist, and surface the error consistently through `validate` and
     runtime config loading.
   * Ensure validation continues collecting independent errors when config or
     file checks fail.
3. Update the item schema:
   * Encode the non-empty title constraint in `src/model.rs` with schemars
     while keeping the 60-character maximum.
   * Regenerate `docs/schema.json` with `cargo run -- schema > docs/schema.json`.
4. Add and update tests:
   * Validator tests for priority gaps, contiguous prioritized backlogs,
     proposed-only backlogs, proposed items excluded from priority rules and
     archive priority exemptions.
   * Tests for empty and whitespace-only titles, the 60-character limit, and
     schema `minLength`/`maxLength` title constraints.
   * Tests for directory or other non-regular backlog/archive paths and
     preserved missing-file errors.
   * Config/validation tests for selected config path collisions with backlog
     and archive paths, including normalized relative paths and custom
     `--config` usage.
   * Tests confirming independent errors are still collected together.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* Priority gaps in prioritized backlog items fail validation; contiguous
  priorities, proposed-only backlogs and archives with historical priority
  gaps/duplicates pass.
* Blank titles fail validation, overlong titles still fail, and
  `docs/schema.json` matches the generated schema with title length bounds.
* Non-regular backlog/archive files and config path collisions produce clear
  validation errors while missing files still report `missing file`.
* Independent config, file and item errors are all collected, and no command
  modifies project files.
* All checks and `cabi validate` pass.

## Out of scope

Updating `PRD.md`, `AGENTS.md`, `README.md` or `CHANGELOG.md` (I33/I34/I35),
enforcing id ordering or contiguity, requiring plan/report files, changing CLI
output formats, and adding new commands or flags.

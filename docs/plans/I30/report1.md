# I30/plan1 — Report

## Summary

Audited user-facing documentation, code/schema, tests and package hygiene for
0.6.0. The docs were already consistent with the read-only CLI after I28/I29;
made a few small clarity, schema-constraint, test-coverage and packaging fixes.

## Findings

* `README.md`, `PRD.md`, `AGENTS.md` and `CHANGELOG.md` agree on the read-only
  commands, manual edit workflow, proposed/null priority rules, config paths,
  path validation and required `details.md` files. No active docs instruct
  users to run the removed `init`/`transition` commands (`CHANGELOG.md` keeps
  them only as historical entries for 0.1.0/0.2.0).
* `docs/schema.json` described the title limit and non-negative priority in
  prose but did not encode `maxLength: 60` or `minimum: 0` as JSON Schema
  constraints.
* `tests/cli.rs` had a duplicated `#[test]` attribute and its schema status
  check omitted `proposed`.
* `Cargo.toml` package exclusions covered notes, plans and JSONL data but not
  a local `docs/cabi_config.json`.
* Backlog/archive/plans consistency checks passed: every item has a valid
  `details.md`, every backlog item has a plan, every implemented plan has a
  report, and ids are unique with no reuse.

## Fixes

* `src/model.rs`: added schemars constraints (`range(min = 0)` on priority,
  `length(max = 60)` on title); regenerated `docs/schema.json`.
* `README.md`: clarified that `schema` does not read or write backlog, archive
  or config files and documents the schema constraints.
* `tests/cli.rs`: removed the duplicate `#[test]`, included `proposed` in the
  schema status check, and asserted the new schema constraints.
* `Cargo.toml`: excluded `docs/cabi_config.json` from published packages.
* `tests/docs.rs`: added a check for the package exclusion list.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (including 12 docs tests).
* `cargo run -- validate` reports `valid`.
* `cargo run -- schema` matches `docs/schema.json` after regeneration.
* `cargo package --list --allow-dirty` includes only crate sources, tests,
  `docs/schema.json` and top-level docs (no plans, notes, data or local config).

## Deviations and remaining risks

* No behavioral CLI changes were needed; I30 stayed within audit/cleanup scope.
* The JSON Schema cannot express conditional rules tied to status (for example
  proposed items must have `null` priority, or the configured id prefix); those
  remain enforced only by `cabi validate`.
* The 0.6.0 version bump, release changelog entry, tag and publish handoff
  remain in I31 by plan scope.

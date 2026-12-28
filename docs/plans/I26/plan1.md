# I26/plan1 — Audit, review and clean up project

## Goal

Review the repository before 0.5.0 and apply small cleanup fixes with tests.

## Steps

1. Review `src/` for dead code, duplication, error handling, path handling and
   storage/validation consistency.
2. Review tests for coverage of default human output, `--json`, markdown table
   formatting/escaping, config/path behavior and schema matching.
3. Review `README.md`, `AGENTS.md`, CLI help, `CHANGELOG.md` and
   `docs/schema.json` for drift against actual behavior.
4. Review Cargo metadata and packaging for warnings, stale keys and expected
   file exclusions; check backlog/archive and item plan/report hygiene without
   touching `docs/notes/`.
5. Fix concrete issues found with focused tests and record findings in the
   execution report.

## Verification

* `cargo fmt --check` passes.
* `cargo clippy --all-targets -- -D warnings` passes without manifest warnings.
* `cargo test` passes.
* `cargo run -- validate` reports `valid`.
* `cargo run -- schema` matches `docs/schema.json`.
* Audit findings and remaining risks are recorded in the report.

## Out of scope

Large refactors, new dependencies, feature changes beyond the 0.5.0 scope and
changes to `docs/notes/`.

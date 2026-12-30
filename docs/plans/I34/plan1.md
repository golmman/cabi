# I34/plan1 — Audit and clean up for 0.7.0

## Goal

Audit the code, validation, CLI, documentation, tests and repository hygiene
for 0.7.0, fix small issues found and record findings and follow-ups in the
report, as described in `details.md`.

## Steps

1. Audit code, validation, CLI and tests:
   * Review `src/` for validation edge cases, error collection, config/path
     handling, read-only behavior and error messages.
   * Check test coverage for strict validation rules, config collisions,
     proposed items, archive exemptions, details files and CLI output/errors.
   * Fix small defects or inconsistencies found and add focused regression
     tests; avoid broad refactors or behavior changes outside the spec.
2. Audit documentation:
   * Compare `PRD.md`, `README.md`, `AGENTS.md` and `CHANGELOG.md` against the
     implemented CLI, schema and validation rules.
   * Fix stale, contradictory or unenforced wording (read-only workflow,
     strict validation limits, optional plan files, schema behavior).
   * Update `tests/docs.rs` assertions only where needed to match clarified
     documentation without brittle exact-prose checks.
3. Check repository hygiene and packaging:
   * Review `Cargo.toml` metadata and `exclude` entries, `.gitignore` and
     tracked/untracked files; inspect the package file list with
     `cargo package --list`.
   * Verify `docs/schema.json` matches generated schema output.
   * Verify backlog, archive, item details, plans and reports are consistent
     and `cabi validate` passes.
4. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`, `cargo run -- validate` and a schema comparison.
5. Write `docs/plans/I34/report1.md` summarizing findings, fixes,
   verification results, remaining risks and follow-up items.

## Verification

* Formatting, clippy, tests and backlog validation all pass.
* Any code or documentation changes are covered by focused tests.
* The checked-in schema matches `cabi schema` output.
* Package metadata/exclusions and repository state are clean and documented.
* `report1.md` records audit findings, fixes, risks and follow-ups.

## Out of scope

Bumping the crate version, updating release links, tagging or publishing the
0.7.0 release (I35).

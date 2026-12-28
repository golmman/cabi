# I19/plan1 — Project audit, review and cleanup

## Goal

Audit the project against the PRD, README, AGENTS.md and current behavior,
then apply small low-risk cleanup fixes so the repository is consistent before
the 0.3.0 release. Keep CLI behavior and validation rules unchanged unless a
clear defect is found and covered by tests.

## Audit checklist

1. Repository hygiene and plan/report rules:
   * Remove stale `.gitkeep` files from plan directories that already contain
     item files.
   * Check every backlog item has `docs/plans/<itemid>/details.md` and at least
     one `plan<N>.md`; add concise plans for `I11` and `I18` where missing.
   * Check completed items have a matching report and no stale or leftover
     files remain.
2. Code and architecture:
   * Review `src/` for dead code, redundant validation/printing paths,
     inconsistent error handling, and stale comments.
   * Verify storage writes remain atomic and ordering/status invariants match
     the documented rules.
   * Verify CLI help, JSON/`--human` output and exit codes match README and
     AGENTS.md.
3. Tests:
   * Confirm unit/integration coverage of model, config, storage, validation
     and every CLI command, including config and `proposed` edge cases.
   * Add missing regression tests for any concrete drift or defect fixed.
4. Documentation and backlog:
   * Fix documentation drift found during review. In particular, README says
     all commands except `transition` are read-only even though `init` writes
     files; correct that statement and keep the docs test in sync.
   * Verify `docs/schema.json` still matches `cabi --human schema` and refresh
     it only if a schema-affecting change is made.
   * Review backlog/archive for outdated items, tags and statuses and update
     only where clearly needed; do not touch `docs/notes/`.

## Steps

1. Perform the audit checklist and record findings in the execution report.
2. Apply the concrete cleanup fixes: stale file removal, missing item plans,
   README read-only wording, and any other small drift or dead code found.
3. Add or adjust focused tests for every behavior/documentation change.
4. Run full verification, write `docs/plans/I19/report1.md`, then transition
   `I19` to `done` and renumber remaining priorities by hand so `0` is next.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test`
* `cargo run -- validate` reports `{"valid":true}`
* `cargo run -- --human schema` matches `docs/schema.json`
  (`git diff --exit-code docs/schema.json`)
* Every backlog item directory has `details.md` and at least one plan; no
  stale `.gitkeep` files remain.

## Out of scope

New features, CLI/validation rule changes without a concrete defect, schema
changes, release publishing (I18), CI workflow creation (I12), cargo-dist setup
(I11), priority auto-renumbering, and changes to `docs/notes/`.

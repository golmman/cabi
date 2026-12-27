# I9/plan1 — Project-wide audit and cleanup

## Goal

Audit code, architecture, tests, documentation and collaboration rules for
cleanliness and drift, then apply small low-risk fixes without changing the
documented CLI behavior or validation contract. Record findings, decisions
and remaining trade-offs in the execution report.

## Audit findings to address

* `src/validate.rs` repeats the non-negative priority check in both file loops
  and reports the blocked-at-priority-0 rule again for archive items, which are
  already rejected for being non-`done`.
* `src/cli.rs` repeats item printing/serialization in `read`, `next` and
  `transition`.
* `tests/cli.rs`, `tests/storage.rs` and `tests/validate.rs` duplicate the
  temporary-directory fixture and cleanup code.
* `AGENTS.md`/`README.md` wording about validation enforcing id "ordering" is
  ambiguous; the validator enforces id format and uniqueness, while priority
  ordering/uniqueness are validated separately, and id gaps remain allowed by
  design.
* `AGENTS.md` does not explicitly connect completing a plan/item with creating
  its report and using `cabi transition <id> done` plus hand renumbering so
  priority `0` remains next.

## Steps

1. `src/validate.rs`:
   * Move the non-negative priority check into `validate_item_common` so it is
     shared by backlog and archive parsing paths.
   * Remove the redundant archive-only blocked-at-priority-0 check; non-`done`
     archive items are already rejected, while backlog blocked items remain
     rejected at priority `0`.
   * Keep all existing validation rules, error wording and line/path context.
2. `src/cli.rs`:
   * Add a small helper that prints an `Item` as compact JSON or labeled human
     fields via `command_error` on serialization failure.
   * Use it from `read`, `next` and `transition` (including same-status
     no-ops), keeping stdout/stderr and exit codes byte-for-byte unchanged.
3. Tests:
   * Add `tests/common/mod.rs` with a shared `TempDir` helper (unique temporary
     directory, optional `docs/` setup, cleanup on drop). Update
     `tests/cli.rs`, `tests/storage.rs` and `tests/validate.rs` to use it,
     preserving existing test names and assertions.
   * Add library validation coverage for a negative priority in the archive and
     for duplicate ids within the archive, since existing tests only cover the
     backlog and cross-file duplicate cases.
   * Keep the existing CLI suite as the end-to-end regression net for the
     refactors; no new dependencies.
4. Documentation and rules:
   * Clarify in `README.md` and `AGENTS.md` that validation enforces id format
     and uniqueness, not id ordering or contiguity; list priority ordering,
     uniqueness and priority-0 requirements separately.
   * Add a concise `AGENTS.md` workflow line: after implementing and reporting
     a plan, transition completed items with `cabi transition <id> done` and
     renumber remaining priorities by hand so `0` is next when needed.
   * Keep the documented CLI surface, output shapes and validation rules
     otherwise unchanged; do not regenerate `docs/schema.json`.
5. After implementation, write `docs/plans/I9/report1.md` summarizing audit
   findings, fixes, verification and any deferred observations, then transition
   `I9` to `done` and validate the backlog/archive.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (all existing and new tests pass)
* `cargo run -- validate` reports `{"valid":true}` after backlog maintenance
* `cargo run -- --human schema` still matches `docs/schema.json`
  (`git diff --exit-code docs/schema.json`)
* Spot-check `cabi` JSON and `--human` output for `read`, `next` and
  `transition` after the shared print helper refactor.

## Out of scope

New CLI commands/flags, validation rule changes, schema changes, cross-file
transactional writes for `transition`, large CLI architecture rewrites,
priority auto-renumbering, changes to user notes, and README redesign.

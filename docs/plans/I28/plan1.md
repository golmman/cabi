# I28/plan1 — Promote PRD to root PRD.md

## Goal

Replace the draft `docs/notes/prd.md` with a clean root `PRD.md` that states
the current and 0.6.0 intended behavior, including the read-only CLI stance.

## Steps

1. Read `docs/notes/prd.md`, `README.md`, `AGENTS.md` and `CHANGELOG.md` to
   gather the current specification and resolved decisions.
2. Write root `PRD.md`:
   * purpose, goals and non-goals;
   * intended workflow with manual file edits and read-only `cabi` commands;
   * storage, config, item model, statuses/priorities and validation rules;
   * CLI commands `validate`, `next`, `read`, `list`, `schema`;
   * item directories, plans/reports and collaboration rules;
   * no `init`/`transition`, no open questions or alignment transcript.
3. Delete `docs/notes/prd.md` (leave other user notes untouched).
4. Update references in `README.md` and `AGENTS.md` from `docs/notes/prd.md` to
   `PRD.md`; check for any other stale references.
5. Verify docs are consistent and run `cargo run -- validate`.

## Verification

* `PRD.md` exists in the repository root and contains no draft Q&A content.
* No tracked file references `docs/notes/prd.md`.
* `README.md` and `AGENTS.md` link to `PRD.md`.
* `cargo run -- validate` reports `valid`.

## Out of scope

Implementing the CLI changes (I29), broader documentation audit (I30) and the
release version bump/tag (I31).

# I28/plan1 — Report

## Summary

Promoted the draft PRD to an authoritative root `PRD.md` describing the
current and 0.6.0 intended behavior, including the read-only CLI stance.

## Changes

* Added root `PRD.md`: purpose/goals/non-goals, manual-edit workflow, storage
  and configuration, item model, statuses and priorities, read-only CLI
  commands (`validate`, `next`, `read`, `list`, `schema`), validation rules,
  item directories and collaboration rules. Removed draft Q&A/alignment
  transcript and references to `init`/`transition`.
* Deleted `docs/notes/prd.md`.
* Updated `AGENTS.md` and `README.md` to link to `PRD.md`.

## Verification

* `cargo run -- validate` reports `valid`.
* `PRD.md` exists at the repository root with no draft Q&A content.
* No stale `docs/notes/prd.md` references remain in `README.md`, `AGENTS.md` or
  other non-historical files. User notes in `docs/notes/notes.md` were left
  untouched as requested; the I28 plan/details files mention the old path only
  as historical context.

## Deviations

* The plan's verification bullet "No tracked file references
  `docs/notes/prd.md`" conflicts with leaving user notes untouched and with
  historical plan/details documents. Only user notes and I28's own historical
  plan files retain references; all active documentation points to `PRD.md`.

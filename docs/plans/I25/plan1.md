# I25/plan1 — Add CHANGELOG.md release history

## Goal

Add a changelog file documenting release history and keep it referenced and
tested.

## Steps

1. Add `CHANGELOG.md` using Keep a Changelog style with sections for 0.5.0,
   0.4.0, 0.3.0, 0.2.0 and 0.1.0, based on existing release notes and reports.
2. Document the 0.5.0 changes: human output default with `--json`, markdown
   table `list` output, changelog addition, audit/cleanup and release prep.
3. Link `CHANGELOG.md` from `README.md`.
4. Add a `tests/docs.rs` test asserting the changelog exists, covers all
   releases and mentions the 0.5.0 CLI/list changes.

## Verification

* `CHANGELOG.md` exists and documents 0.5.0 and prior releases.
* README references the changelog.
* Documentation tests pass.
* Formatting, lints, tests and validation pass.

## Out of scope

Automating changelog generation, release-date tooling, or publishing.

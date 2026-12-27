# I8/plan1 — Report

## Result

Implemented the documentation update as planned:

* `README.md` now documents the six-command surface, global `--human` placement,
  JSON/human output shapes, validation output and exit codes, transition and
  archive semantics, runtime/usage errors, the enforced validation rules, and
  `docs/schema.json` regeneration.
* `AGENTS.md` now uses the actual CLI invocation, lists all six commands
  including `schema`, summarizes the implemented validation rules, records the
  JSON-default/`--human` and exit-code conventions, and requires schema
  regeneration and `cabi validate` after relevant edits. Existing session,
  item-directory, plan/report and commit rules remain unchanged in substance.
* `tests/docs.rs` adds standard-library-only checks that `README.md` and
  `AGENTS.md` mention the documented CLI surface, `--human`, backlog/archive
  paths, `docs/schema.json`, validation usage and core workflow terms. No
  existing tests or source files were modified.

## Verification

* `cargo fmt --check` passed.
* `cargo clippy --all-targets -- -D warnings` passed.
* `cargo test` passed (29 CLI, 2 docs, 6 model, 9 storage, 11 validate tests).
* Regenerating with `cargo run -- --human schema` matched `docs/schema.json`
  byte-for-byte.
* `cargo run -- validate` reported `{"valid":true}` after backlog maintenance.

## Challenges, surprises and deviations

* No deviations from the plan. The plan asked for the sequential-id/validator
  mismatch to be recorded for I9 rather than fixed here: `src/validate.rs`
  validates id format (`I<digits>`, no leading zeros) and uniqueness across
  files, but does not enforce contiguous sequential numbering from `I0`.
  Documentation now distinguishes this hand-maintained workflow rule from the
  enforced rules; this remains an audit note for I9.

# I26/plan1 — Report

## Summary

Audited the code, tests, documentation, manifest, schema and repository
hygiene before the 0.5.0 release. Fixed the concrete issues found and recorded
remaining accepted risks.

## Audit findings and fixes

* Manifest/package hygiene: `package.changelog` in `Cargo.toml` is not a
  supported Cargo field and caused a manifest warning; removed it. Cargo still
  packages `CHANGELOG.md` automatically (24 files in the package).
* Markdown table alignment: minimum column width was raised to three
  characters so separator rows align with headers and values for short columns
  such as `id`.
* Documentation: README, AGENTS.md and CLI help now consistently describe
  human output as default and `--json` as the JSON selector; no `--human`
  references remain in current docs or tests.
* Tests: added default-human, global `--json`, markdown alignment/escaping and
  changelog coverage; full suite is 125 passing tests.
* Code/architecture: module boundaries remain clear; storage writes stay
  atomic, validation reuses the model parser and id helpers, and no dead code
  or clippy warnings remain.
* Repository/backlog hygiene: every backlog and archived item has `details.md`
  and at least one plan; implemented items have reports. `docs/notes/` was not
  modified. `docs/schema.json` still matches generated output.

## Remaining accepted risks

* Path collision checks remain lexical (configured files need not exist).
* On config errors `validate` still checks default fallback backlog/archive
  files without prefix/details checks.
* `transition` still preserves priorities between non-proposed states and does
  not auto-renumber, matching documented behavior.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed without manifest
  warnings.
* `cargo test` — all 125 tests pass.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json`.

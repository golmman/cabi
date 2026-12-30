# I34/plan1 — Report

## Summary

Audited the code, validation logic, CLI, tests, documentation, schema, package
metadata and repository state for 0.7.0. No code defects were found; fixed a
few documentation inconsistencies around required item details files and
confirmed all checks pass.

## Findings

* Code and validation: `src/` matches the documented read-only behavior,
  config/path validation, strict priority rules, proposed/null-priority rules,
  archive exemptions, details-file checks and independent error collection.
  No behavior changes or broad refactors were needed.
* Tests: coverage includes strict validation rules, config collisions,
  proposed items, archive priority exemptions, details files, read-only
  behavior and CLI human/JSON output and error paths. All 117 tests pass.
* Documentation: `PRD.md`, `README.md` and `AGENTS.md` agree on the read-only
  CLI, strict validation, configurable paths and optional plans, but
  `README.md` still called details files "short" (no length rule exists) and
  described details/plans as "conventional" or "planned" in a few places even
  though `details.md` is required under the configured plans path.
* Schema and packaging: `docs/schema.json` matches `cabi schema` output.
  `Cargo.toml` metadata is complete and `cargo package --list` excludes notes,
  plans, backlog, archive and local config while including sources, tests,
  top-level docs and `docs/schema.json`.
* Repository and backlog hygiene: every backlog and archived item has
  `details.md`; every archived item has a plan and report; item ids are unique
  and backlog priorities are contiguous. The pre-existing uncommitted edit in
  `docs/notes/notes.md` was left untouched.

## Fixes

* `README.md`: removed the unenforced "short" qualifier from the required
  `details.md` description, clarified that `schema` does not require item
  details files, and aligned workflow wording with the required `details.md`
  under the configured plans path.
* `PRD.md`: clarified that detailed item context lives in `details.md` under
  the configured plans path (default `docs/plans/<itemid>/`) rather than being
  merely conventional.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 117 tests passed.
* `cargo run -- validate` — `valid`.
* `cargo run -- schema` matches `docs/schema.json`.
* `cargo package --allow-dirty --no-verify --list` — expected package contents
  only.

## Remaining risks and follow-ups

* Path collision checks remain lexical because configured files need not
  exist; symlink or canonical-path collisions are not detected.
* On config errors, `validate` still falls back to checking default
  backlog/archive paths without prefix or details checks, matching existing
  documented behavior.
* JSON Schema cannot express status-dependent rules (such as proposed items
  requiring `null` priority) or the configured id prefix; those remain enforced
  only by `cabi validate`.
* Title validation permits embedded newlines; human `read`/`next` output
  prints titles verbatim. This is accepted for now and not a 0.7.0 blocker.
* The 0.7.0 version bump, changelog entry, tag and publish handoff remain in
  I35.

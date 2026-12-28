# I19/plan1 — Report

## Audit findings and fixes

* Repository hygiene:
  * Removed stale `.gitkeep` files from all item directories that already
    contained details, plans and reports.
  * Added concise `plan1.md` files for backlog items `I11` and `I18`, which had
    details but no plan; all backlog items now have `details.md` and at least
    one plan, and all archived items have a matching report.
* Code:
  * Found a real defect in `src/model.rs`: `RequiredPriority` delegated to
    `Option<i64>` deserialization, so serde's missing-field handling silently
    accepted an absent `priority` as `null`, contrary to the documented schema
    and I17 report. Replaced it with an explicit visitor that rejects missing
    fields while still accepting integers and JSON `null`.
  * Reviewed config, storage, validation and CLI code for dead code, duplicate
    validation/printing paths and stale comments; no other cleanup was needed.
    Atomic writes, backlog sorting with proposed items last, CLI help, output
    shapes and exit codes match the documented behavior.
* Tests:
  * Added `tests/model.rs` regression coverage for rejecting a missing
    `priority` field, and kept the existing CLI/model/config/storage/validation
    suites as the end-to-end coverage net.
* Documentation:
  * Corrected `README.md` so it states that `init` and `transition` are the
    writing commands rather than only `transition`.
  * Updated `tests/docs.rs` to assert that README wording and reject the old
    read-only claim.
  * Reviewed `AGENTS.md`, plans and reports for drift; backlog priorities and
    statuses were current, and `docs/schema.json` still matches
    `cabi --human schema` (no schema change).

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all suites pass (103 tests total).
* `cargo run -- validate` — `{"valid":true}`.
* `cargo run -- --human schema` matches `docs/schema.json` (no diff).
* Every backlog item directory has `details.md` and at least one plan; no
  stale `.gitkeep` files remain.

## Observations

* `transition` intentionally preserves priorities between non-proposed states,
  so transitioning a priority `0` item to `blocked` still requires manual
  renumbering to satisfy validation; this matches the documented I5/I17
  transition scope and was left unchanged.

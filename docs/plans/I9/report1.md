# I9/plan1 report — Project-wide audit and cleanup

## Audit findings

* `src/validate.rs` duplicated the non-negative priority check in the backlog
  and archive loops and repeated the blocked-at-priority-0 rule for archive
  items that were already rejected for not being `done`.
* `src/cli.rs` repeated item serialization and printing in `read`, `next` and
  `transition`.
* `tests/cli.rs`, `tests/storage.rs` and `tests/validate.rs` each carried their
  own temporary-directory setup and cleanup.
* `AGENTS.md` and `README.md` described id validation as enforcing "ordering",
  blurring it with priority ordering, and `AGENTS.md` did not state the
  post-plan transition/renumbering workflow.

## Changes

* Moved the non-negative priority check into `validate_item_common` and removed
  the redundant archive checks. Error wording and path/line context are
  unchanged; backlog and archive still reject negative priorities, and blocked
  items at priority `0` are still rejected in the backlog.
* Added `print_item` in `src/cli.rs` and used it from `read`, `next` and
  `transition`, including same-status no-ops.
* Added `tests/common/mod.rs` with a shared `TempDir` helper (`new`,
  `with_docs`, `write_docs`) and migrated the three integration suites to it.
  Existing test names and assertions are preserved.
* Added validation tests for a negative archive priority and duplicate ids
  within the archive.
* Clarified in `README.md` and `AGENTS.md` that validation enforces id format
  and uniqueness, not id ordering or contiguity, and listed priority ordering,
  uniqueness and priority-0 rules separately. Added the `cabi transition <id>
  done` plus hand renumbering workflow line to `AGENTS.md`.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` — all suites pass, including the two new validation tests.
* `cargo run -- --human schema` matches `docs/schema.json` (no schema change).
* Spot-checked JSON and `--human` output for `read`, `next` and same-status
  `transition`; files remained unchanged.

## Deferred observations

* `transition` still writes backlog and archive separately rather than in one
  cross-file transaction; this remains out of scope for the minimal CLI.
* Priority renumbering remains a manual workflow rule; no automatic
  renumbering was added.
* The shared test helper allows unused methods because each integration test
  crate compiles it independently and uses a different subset.

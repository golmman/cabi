# I33/plan1 — Update PRD and docs for strict validation

## Goal

Align `PRD.md`, `AGENTS.md`, `README.md` and documentation tests with the
strict 0.7.0 validation rules and the optional-plan workflow described in
`details.md`.

## Steps

1. Update `PRD.md`:
   * State that prioritized backlog priorities are contiguous from `0`
     through `n - 1`, in addition to being unique, sorted ascending and
     including `0` when prioritized items exist.
   * State that archive priorities are historical and exempt from ordering,
     uniqueness and contiguity rules while remaining non-negative integers.
   * Require titles to be non-empty/non-blank and at most 60 characters.
   * Require backlog and archive to be regular files, and reject config paths
     that resolve to the same path as backlog or archive.
   * Clarify that IDs enforce format and global uniqueness only; sequential
     allocation and "never reuse" remain manual workflow rules.
   * Clarify that every item requires `details.md`, while `plan<N>.md` files
     are optional for a valid backlog state and are typically drafted in
     separate sessions.
   * Align the item model and item-directory/workflow sections with these
     rules without changing unrelated behavior.
2. Update `AGENTS.md` manual-editing and validation guidance to match:
   * priority contiguity for prioritized backlog items and archive priority
     exemptions;
   * non-empty/non-blank titles;
   * regular backlog/archive files and config path collisions;
   * ID format/uniqueness limits and the manual "never reuse" rule;
   * items may exist with only `details.md` before plans are drafted, while
     at least one plan remains required to execute an item.
3. Update `README.md` configuration, manual-edit, item-directory and
   validation sections so users understand what is enforced versus manual,
   including priority contiguity, archive exemptions, blank titles, regular
   files, config collisions, ID limits, and refinement leaving plan
   directories with only `details.md`.
4. Update `tests/docs.rs` with focused documentation assertions covering the
   clarified terms and constraints (priority contiguity, archive exemption,
   non-blank titles, regular files, config path collisions, ID limits and
   optional plan files), avoiding brittle exact-wording checks.
5. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo run -- validate`.

## Verification

* `PRD.md`, `AGENTS.md` and `README.md` consistently document the strict
  validation rules implemented in I32 and distinguish enforced rules from
  manual workflow rules.
* All three documents state that `details.md` is required while plan files are
  optional in a valid backlog state.
* Documentation tests cover the new terms and constraints without asserting
  brittle prose.
* Formatting, clippy, tests and backlog validation all pass.

## Out of scope

Changing validation code, schema or CLI behavior; auditing unrelated docs or
packaging; preparing the 0.7.0 release (I34/I35).

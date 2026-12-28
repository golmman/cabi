# I17/plan1 — Report

Implemented `proposed` status with `priority: null` as planned.

## Changes

* Added `Status::Proposed` and made `Item.priority` an `Option<i64>` that
  serializes as `null` for proposed items. Deserialization still requires the
  `priority` field; missing priority is rejected rather than defaulting to
  `null`.
* Updated validation: proposed items require `null` priority, non-proposed
  items require a non-negative integer, prioritized backlog items keep
  uniqueness/ascending/priority-`0` rules, prioritized items may not follow
  proposed items, and proposed-only backlogs are valid without priority `0`.
* Updated storage to sort prioritized items ascending followed stably by
  proposed items.
* Updated `next`, human formatting, `transition` priority assignment when
  entering/leaving `proposed`, and status help/error text.
* Regenerated `docs/schema.json` and documented the new rules in README and
  AGENTS.
* Added model, storage, validation, CLI and documentation/schema tests.

## Surprises and deviations

* Schemars' `#[schemars(required)]` replaces an `Option<T>` field schema with
  the non-optional schema, dropping the nullable type. Instead the schema uses
  the normal nullable `Option<i64>` schema plus a container-level required
  extension and explicit `deny_unknown_fields`, while a manual `Deserialize`
  wrapper keeps missing `priority` invalid.
* Updating the tests required wrapping existing `Item.priority` values in
  `Some(...)` and adding coverage for null priorities.

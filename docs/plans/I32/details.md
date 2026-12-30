# I32 Enforce strict validation rules

Tighten `cabi validate` so the read-only workflow has strict automated checks
for config, backlog and archive correctness.

Scope:
* Prioritized backlog priorities must be contiguous from `0` through `n-1`
  (in addition to being unique, sorted ascending and including `0` whenever
  prioritized items exist). Proposed items are excluded, and a proposed-only
  backlog remains valid without priority `0`.
* Reject empty or whitespace-only item titles while keeping the 60-character
  maximum. Encode the non-empty constraint in the item schema and regenerate
  `docs/schema.json`.
* Report configured backlog and archive paths that exist but are not regular
  files as validation errors instead of generic I/O failures; keep the
  existing missing-file error.
* Reject the selected config path resolving to the same path as the configured
  backlog or archive path, alongside the existing backlog/archive collision
  check.
* Keep ID checks limited to format and global uniqueness; do not enforce ID
  ordering or contiguity, and do not require `plan<N>.md` files. `details.md`
  remains required for every item.
* Add and update validator tests covering priority gaps, contiguous and
  proposed-only backlogs, archive priority exemptions, blank titles,
  non-regular backlog/archive files, config path collisions and independent
  error collection.
* Keep validation read-only and collect all independent errors.

# I18/plan1 — Report

## Result

Release `0.3.0` is prepared locally: crate version bumped, all checks and
package dry-run passed, release commit created and annotated tag `v0.3.0`
created locally. Publishing to crates.io, pushing the tag and creating the
GitHub release remain blocked on missing credentials, so `I18` is marked
`blocked` and responsibility for the next item moved to `I12`.

## Changes

* Bumped the crate version from `0.2.0` to `0.3.0` in `Cargo.toml` and
  refreshed `Cargo.lock`; `cabi --version` reports `cabi 0.3.0`.
* Created release commit `f71f873` (`execute I18/plan1`) and annotated tag
  `v0.3.0` pointing at it.
* Transitioned `I18` to `blocked` and renumbered backlog priorities by hand:
  `I12` priority `0`, `I11` priority `1`, `I18` priority `2`.
* No CLI, schema or metadata changes were needed.

## Verification

* `I16` and `I17` are done in the archive; tree was clean before the release
  changes.
* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all suites pass (103 tests total).
* `cargo run -- validate` — `{"valid":true}`.
* `cargo run -- --human schema` matches `docs/schema.json` (no diff).
* `cargo package --list` — 23 expected files; no notes, plans or
  backlog/archive files are packaged.
* `cargo publish --dry-run` — packaged 23 files (184.1KiB, 41.7KiB compressed),
  compiled and verified `cabi v0.3.0`, then aborted upload as expected.

## Release notes (for GitHub release `v0.3.0`)

* Add optional `docs/cabi_config.json` with `issue_prefix` to customize the
  item id prefix (default `I`), with validation of the config file.
* Add `proposed` status with nullable priority: proposed items have
  `priority: null`, stay in the backlog without participating in priority
  ordering, and get the next free priority when leaving `proposed`.

## Resolution

On 2026-12-28 the user reported that `0.3.0` is published on crates.io;
therefore the publish blocker is resolved. `I18` was transitioned to `done` and
moved to the archive. The backlog now only holds the proposed items `I11` and
`I12`, so no priority `0` item is needed.

## Blockers and next steps

* No crates.io token is available in this environment (`CARGO_REGISTRY_TOKEN`
  and Cargo credentials are absent); `cargo publish` failed with
  `error: no token found, please run 'cargo login' or use environment variable
  CARGO_REGISTRY_TOKEN`.
* The repository remote requires GitHub SSH/HTTPS credentials (SSH host key
  verification fails and no `gh` CLI/token is available), so tag `v0.3.0`
  cannot be pushed and the GitHub release cannot be created here.
* To finish after supplying credentials: run `cargo publish` from the release
  commit, `git push origin v0.3.0`, then create GitHub release `v0.3.0` with
  the notes above, transition `I18` to `done` and renumber remaining
  priorities so `0` is next.

# I10/plan1 report — Publish 0.1.0 crate to crates.io

## Result

The crate metadata, packaging check and publish dry-run are complete. The
actual crates.io publish and GitHub release are blocked on missing credentials
and remote access, so the item is marked `blocked` rather than `done`.

## Changes

* Added crates.io metadata to `Cargo.toml`: `description`, `repository`,
  `readme`, `keywords` and `categories`. Kept `name`, `version`, `edition` and
  `license` unchanged.
* Added `exclude` entries for `docs/notes`, `docs/plans`,
  `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl` so the packaged crate
  contains only source, tests, README, LICENSE, AGENTS.md, Cargo metadata and
  `docs/schema.json` (needed by the schema test).
* Added `cargo_manifest_has_crates_io_metadata` in `tests/docs.rs` to keep the
  required crates.io fields covered by `cargo test`.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — passed (all existing suites plus the new manifest test).
* `cargo package --list --allow-dirty` — 22 files: source, tests, README,
  LICENSE, AGENTS.md, Cargo metadata, `.cargo_vcs_info.json`, `.gitignore` and
  `docs/schema.json`; no notes, plans or backlog/archive files.
* `cargo publish --dry-run --allow-dirty` — packaged 22 files (131.3KiB,
  33.5KiB compressed), verified compilation, then aborted upload as expected
  for a dry run.

## Blockers and deviations

* `cargo publish --allow-dirty` failed with exit code 101:
  `error: no token found, please run 'cargo login' or use environment variable
  CARGO_REGISTRY_TOKEN`. No crates.io credentials are available in this
  environment, so 0.1.0 was not published and `cargo install cabi --version
  0.1.0` was not confirmed.
* GitHub release steps were not performed. `git ls-remote origin HEAD` failed
  with `Host key verification failed`, no `gh` CLI is installed, and no GitHub
  credentials are available. No local `v0.1.0` tag was created so that the tag
  can be placed on the actually published commit.
* To finish I10: provide crates.io credentials (or `CARGO_REGISTRY_TOKEN`) and
  run `cargo publish`; then create/push annotated tag `v0.1.0` and publish the
  GitHub release with release notes covering `validate`, `next`, `list`,
  `read`, `transition` and `schema`. No implementation changes are needed
  beyond committing these changes.

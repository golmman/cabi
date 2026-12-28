# I20/plan1 report — Configure paths

## Summary

Implemented configurable backlog, archive and plans paths in `Config`,
centralized resolution in `ProjectPaths`, and added a global `--config <path>`
option defaulting to `docs/cabi_config.json`. All file-reading/writing commands
and validation now use the resolved paths; `schema` still ignores config.
Updated README, AGENTS.md and tests.

## Challenges and surprises

* The previous test asserted that `init` ignores malformed config. Since `init`
  must create configured paths, it now loads config (like other file-writing
  commands) and reports malformed config errors; the test was updated. `schema`
  remains config-independent.
* On config errors, `validate` still checks the default fallback paths without
  per-id checks, preserving collection of structural errors alongside the
  config error.

## Deviations

* Kept the existing no-argument storage wrappers (reimplemented via
  `ProjectPaths::default()`) so existing unit tests continue to cover default
  behavior, while the CLI uses path-taking functions.
* Kept `--config` as `PathBuf` and reused the existing JSON/`--human` error path.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test`
* `cargo run -- validate` -> `{"valid":true}`
* `cargo run -- --human schema` matches `docs/schema.json`

## Out of scope

Path-value validation and per-item `details.md` checks remain for I21.

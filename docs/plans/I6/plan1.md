# I6/plan1 — Generate JSON schema documentation with schemars

## Goal

Implement `cabi schema` with `schemars` to print a JSON schema for backlog
items. Emit compact JSON by default and pretty-printed JSON with `--human`,
touch no backlog/archive files, check in the generated schema as
`docs/schema.json`, and keep it synchronized with the command via a test. Keep
all existing commands unchanged.

## Steps

1. `Cargo.toml`:
   * Add `schemars = { version = "1", features = ["derive"] }`.
   * Update `Cargo.lock` by building/testing; do not add any other dependency.
2. `src/model.rs`:
   * Derive `schemars::JsonSchema` on `Status` and `Item` alongside the existing
     serde derives/attributes.
   * Add concise doc comments on `Item` fields and `Status` variants so the
     generated schema carries useful descriptions. Keep validation rules in
     `src/validate.rs`; do not duplicate complex validation logic in schema
     attributes.
3. `src/schema.rs` and `src/lib.rs`:
   * Add a `schema` module exposing
     `pub fn item_schema() -> Result<serde_json::Value, serde_json::Error>`
     that builds the schema with `schemars::schema_for!(Item)` and converts it
     to a `serde_json::Value`.
   * Register `pub mod schema;` in `src/lib.rs`.
4. `src/cli.rs`:
   * Replace the `Command::Schema` stub with `run_schema(human)`.
   * `run_schema` obtains `cabi::schema::item_schema()`, maps errors through
     `command_error`, and prints compact JSON (`serde_json::to_string`) plus a
     newline by default, or pretty-printed JSON (`serde_json::to_string_pretty`)
     plus a newline with `--human`.
   * Do not read or write any files. Return exit code 0 on success.
5. `docs/schema.json`:
   * Generate and commit it with `cargo run -- schema --human > docs/schema.json`
     so it is pretty-printed with a trailing newline and matches the command's
     `--human` output byte-for-byte.
6. Tests in `tests/cli.rs`:
   * Remove the now-obsolete `assert_stub` helper and `commands_reach_stubs`
     test. Update `human_flag_is_global` so `--human schema` and `schema
     --human` both succeed with identical stdout and empty stderr.
   * Add CLI tests covering:
     * `schema` in a temporary directory without `docs/` succeeds, writes
       nothing to stderr, prints one compact JSON line with a trailing newline,
       and the parsed schema describes `Item`: properties include `id`,
       `priority`, `title`, `status`, `tags`, unknown properties are rejected
       (`additionalProperties: false`), and the status enum contains `todo`,
       `doing`, `blocked`, and `done` (look up the status definition wherever
       schemars places it, e.g. `$defs` or `definitions`, instead of hardcoding
       one draft layout).
     * `--human schema` prints indented multi-line JSON, parses to the same
       value as default output, and matches the checked-in `docs/schema.json`
       byte-for-byte (read it from `CARGO_MANIFEST_DIR`).
     * `schema` touches no backlog files: running it in a temp dir with missing
       files creates no `docs/` directory, and running it where backlog/archive
       files exist leaves their bytes unchanged.
     * A malformed/unwritable situation is not required for schema since it
       reads no files; keep existing command tests passing unchanged.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (all existing and new tests pass)
* `cargo run -- schema` prints compact JSON; `cargo run -- --human schema`
  prints pretty JSON matching `docs/schema.json`
* Regenerating with `cargo run -- schema --human > docs/schema.json` leaves the
  file unchanged (`git diff --exit-code docs/schema.json`)
* `cargo run -- validate` still reports `{"valid":true}` after normal backlog
  maintenance.

## Out of scope

README/agent documentation updates (I8), project-wide audit fixes (I9),
validation rule changes, runtime JSON-schema validation of backlog files,
schemas for validate errors or other CLI output, new CLI flags, and changes to
existing command behavior or backlog/archive content beyond normal maintenance.

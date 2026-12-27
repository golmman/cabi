# I1/plan1 — Item model and JSONL storage

## Goal

Provide the shared item model and JSONL storage primitives used by the CLI
commands, exposed through a library target (`src/lib.rs`) and covered by tests.
CLI command behavior stays stubbed until I2–I5.

## Steps

1. Add `src/lib.rs` with `pub mod model;` and `pub mod storage;` (same package
   and version; binary target remains `src/main.rs`).
2. `src/model.rs`:
   * `Status` enum (`Todo`, `Doing`, `Blocked`, `Done`) with lowercase serde
     names plus `Display` and `FromStr` (invalid values return an error).
   * `Item` struct with fields in canonical order `id`, `priority`, `title`,
     `status`, `tags`; derive `Debug`, `Clone`, `PartialEq`, `Eq`,
     `Serialize`, `Deserialize`.
   * Deserialization requires `id`, `priority`, `title`, `status`; `tags`
     defaults to `[]`; unknown fields are rejected (`deny_unknown_fields`);
     serialization always includes `tags` (including `[]`).
   * Small helpers: `Item::to_json_line()` (compact JSON, no newline) and
     `Item::from_json_line(line)` with the line parsed as one object.
3. `src/storage.rs`:
   * Path constants `BACKLOG_PATH = "docs/cabi_backlog.jsonl"` and
     `ARCHIVE_PATH = "docs/cabi_archive.jsonl"`.
   * `StorageError` enum implementing `Display` and `std::error::Error`,
     reporting missing files, malformed JSON with line number, rejected blank
     lines with line number, and I/O failures.
   * `read_items(path)` / `read_backlog()` / `read_archive()`: missing file is
     an error; split into lines, reject blank lines, parse each non-empty line
     as an `Item`. Empty file yields an empty vec.
   * `write_items_atomic(path, items)`: serialize one item per line with
     trailing newline (empty vec writes an empty file); write to a temporary
     file in the same directory, flush/sync, then rename over the target;
     remove the temp file on failure. Create parent directory if needed.
   * `write_backlog(items)`: sort a clone by `priority` ascending before
     writing. `write_archive(items)`: preserve given order.
4. Tests (unit tests in modules and/or `tests/storage.rs`, using only `std`):
   * `Item` JSON roundtrip; omitted `tags` defaults to `[]`; serialized JSON
     always contains `"tags":[]`; unknown fields and invalid status fail;
     status string/display/parse roundtrip.
   * Reading valid JSONL yields items in file order; blank line and invalid
     JSON fail with the 1-based line number; missing file fails.
   * Atomic write + read roundtrip; canonical trailing newline and tags;
     `write_backlog` sorts by ascending priority while `write_archive`
     preserves order; overwriting an existing file works and leaves no temp
     file behind. Use unique temporary directories under `std::env::temp_dir`
     and clean them up.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (existing CLI tests still pass)
* Confirm no new dependencies and `cargo run -- --help` is unchanged.

## Out of scope

Validation rules/commands (I2), `list`/`read`/`next`/`transition` behavior
(I3–I5), schema generation (I6), and any changes to backlog files.

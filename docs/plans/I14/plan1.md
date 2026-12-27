# I14/plan1 — Bootstrap new projects with `cabi init`

## Goal

Give new projects a safe, one-command way to create the two empty backlog files
and document the remaining manual setup (`AGENTS.md`, `docs/plans/`) in the
README.

## Steps

1. Add `cabi init` to the CLI:
   * Creates `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl` as empty
     files (and the `docs/` directory if needed).
   * Never overwrites or truncates existing files; existing files are reported
     as skipped and left byte-for-byte unchanged.
   * Output JSON by default: `{"created":[...],"skipped":[...]}` listing the
     affected paths in fixed order (backlog, archive); with `--human`, print
     `created <path>` / `skipped <path>` lines (or nothing if all skipped).
   * Do not read or validate existing files; `init` only provisions missing
     files. Propagate I/O errors with the existing JSON/human error format and
     exit code `1`.
2. Update `README.md`:
   * Add `init` to the Usage command list.
   * Add a short "Bootstrap a project" subsection showing `cabi init` and the
     manual steps it does not cover: create `AGENTS.md` (workflow rules) and
     one `docs/plans/<itemid>/` directory per item with `details.md` and
     `plan<N>.md`/`report<N>.md`.
   * Mention that `cabi init` never overwrites existing backlog/archive files.
3. Add tests:
   * In `tests/cli.rs`, cover `init` on an empty temp directory (creates
     `docs/`, both empty files, JSON and `--human` output), idempotent rerun
     (skips both, files unchanged), partially existing files (only missing file
     created, existing content preserved), and I/O error propagation (e.g. a
     path blocker such as a file named `docs`).
   * Extend `tests/docs.rs` to assert `README.md` mentions `init` and the
     bootstrap section covers `AGENTS.md` and `docs/plans/`.
4. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
   `cargo test`.

## Verification

* `cabi init` in a directory without `docs/` creates the directory and two
  empty JSONL files; a second run changes nothing.
* Existing backlog or archive content is never modified by `cabi init`.
* `README.md` documents `cabi init` and the manual project setup it leaves to
  the user.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass.
* `cargo run -- validate` still reports `{"valid":true}`.

## Out of scope

Generating `AGENTS.md` or `docs/plans/` templates from the binary, interactive
prompts, schema changes, installation and release tasks (I11/I10/I13).

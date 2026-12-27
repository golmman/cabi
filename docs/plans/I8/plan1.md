# I8/plan1 — Finalize README usage and agent instructions

## Goal

Bring `README.md` and `AGENTS.md` in line with the implemented CLI and
workflow: JSON-by-default output, global `--human`, `cabi schema` and
`docs/schema.json`, error/exit-code behavior, validation rules, transition and
archive semantics, output shapes, and the now-available `cabi` commands in the
backlog workflow. Documentation-only changes; add a small test that keeps the
documented CLI surface synchronized with the binary.

## Steps

1. `README.md` — update the Usage and reference sections:
   * Commands: keep the six-command list and clarify `--human` works before or
     after the subcommand.
   * Output shapes and exit codes:
     * JSON compact on stdout by default, one line per command; `--human`
       gives labeled fields (`id`, `priority`, `title`, `status`, `tags`),
       with lists separated by blank lines.
     * `validate` JSON is `{"valid":true}` or
       `{"valid":false,"errors":[...]}`; `--human` prints `valid` or one
       `path:line: message` (or `path: message`) error per line. Exit 0 when
       valid, 1 when invalid.
     * `list` returns a JSON array in file order (empty backlog: `[]`, or no
       output with `--human`); `read` searches backlog then archive;
       `next` returns the priority 0 backlog item (including `doing`, never
       `blocked`).
     * `transition <id> <status>`: all transitions are allowed; same-status is
       a successful no-op that writes nothing; entering `done` moves the item
       from backlog to the archive (appended, archive order preserved);
       leaving `done` removes it from the archive and inserts it into the
       backlog sorted by ascending priority; non-`done` updates in place and
       preserves priority, title and tags.
     * `schema` prints the compact or pretty JSON schema matching
       `docs/schema.json`; reads/writes no backlog files.
     * Runtime errors (unknown id, missing/malformed files, invalid status,
       blocked priority 0, no priority 0 item, I/O) exit 1 with a structured
       `{"error":"..."}` on stderr by default, or a plain message with
       `--human`. CLI usage errors exit 2.
   * Validation rules actually enforced by `src/validate.rs`: both files
     required; no blank lines; each line valid JSON with only the five fields
     (`tags` defaults to `[]`); valid status; title at most 60 characters;
     id format `I<digits>` without leading zeros and unique across backlog
     and archive; priorities non-negative, unique within the backlog, sorted
     ascending in the backlog, contained priority 0 whenever the backlog is
     non-empty; `done` only in the archive and non-`done` only in the
     backlog; `blocked` never at priority 0.
   * Mention `docs/schema.json` as the generated schema (regenerate with
     `cabi --human schema > docs/schema.json`).
   * Keep the human/agent sections concise and point to `AGENTS.md`.
2. `AGENTS.md`:
   * Replace "once the tool is available" with the actual invocation
     (`cargo run -- ...` or an installed `cabi` binary) and reference all six
     commands including `cabi schema`.
   * Align the validation summary with the implemented rules above; state
     that sequential id numbering from `I0` and priority reuse/renumbering are
     workflow rules maintained by hand (validator enforces format, uniqueness
     and ordering, not id contiguity). Record the pre-existing mismatch
     between "sequential ids" and the validator in the report as an audit
     note for I9 rather than changing code here.
   * Document the JSON-by-default / `--human` convention and error/exit-code
     behavior briefly, plus the workflow step of regenerating
     `docs/schema.json` after schema-affecting changes and running
     `cabi validate` after backlog edits.
   * Keep sessions, plan/report, item-directory and commit rules unchanged in
     substance; tighten wording only where stale.
3. Tests — add `tests/docs.rs` (std only, no new dependencies):
   * Assert `README.md` mentions every subcommand listed by `cabi --help`
     (`validate`, `next`, `read`, `list`, `transition`, `schema`), the global
     `--human` flag, the two JSONL file paths, and `docs/schema.json`.
   * Assert `AGENTS.md` mentions the six commands, `--human`, validation
     command usage, and the session/plan/report terms already relied on.
   * Keep assertions on documented surface and paths, not brittle prose
     wording, so minor rewording does not break tests.
   * Do not modify existing CLI/model/storage/validate tests.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` (all existing tests plus new docs tests pass)
* Cross-check each documented claim against `src/cli.rs`, `src/main.rs`,
  `src/validate.rs`, `src/storage.rs` and `tests/cli.rs` behavior.
* `cargo run -- validate` still reports `{"valid":true}`; docs edits do not
  alter backlog/archive content beyond normal maintenance.

## Out of scope

Code or validation-rule changes (including adding sequential-id validation;
record for I9), README redesign, new CLI commands/flags, schema regeneration
(must remain byte-identical to `docs/schema.json`), translations, and
project-wide audit fixes.

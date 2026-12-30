# I29/plan1 — Make CLI read-only and document manual edits

## Goal

Remove all mutating CLI commands and make the file-first, read-only CLI contract
clear in code, tests and documentation.

## Steps

1. Remove `init` and `transition` from `src/cli.rs` and any helper code used
   only by them; keep `validate`, `next`, `read`, `list` and `schema`.
2. Update/remove tests in `tests/` that exercise `init` or `transition`; add or
   adjust CLI tests confirming only the read-only subcommands exist and that
   no command creates or modifies backlog/archive files.
3. Update `README.md`:
   * usage list without `init`/`transition`;
   * replace the `init` bootstrap section with manual file-creation steps;
   * remove transition behavior docs and describe status/archive changes as
     manual edits followed by `cabi validate`;
   * state the read-only stance prominently.
4. Update `AGENTS.md`:
   * command list and CLI conventions without `init`/`transition`;
   * explicit manual-edit rule for backlog and archive changes;
   * manual transition/archive/proposed-priority rules;
   * completion workflow uses hand edits plus `cabi validate`.
5. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
   and `cargo run -- validate`.

## Verification

* `cabi --help` lists only `validate`, `next`, `read`, `list` and `schema`.
* Tests pass and cover that read-only commands do not modify files.
* README/AGENTS contain no remaining instructions to use `init` or
  `transition`, and clearly describe manual editing.
* `cargo run -- validate` reports `valid`.

## Out of scope

PRD promotion (I28), broader audit/documentation cleanup (I30), release version
bump and tag (I31), and any new edit commands.

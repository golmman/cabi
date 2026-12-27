# I14/plan1 report — Bootstrap new projects with `cabi init`

## Summary

Added `cabi init` and `init_backlog_files` in `src/storage.rs`. It creates
`docs/` and empty backlog/archive files using `create_new`, so existing files
are skipped without being read or modified. Output is
`{"created":[...],"skipped":[...]}` in fixed backlog/archive order, with
`--human` printing `created`/`skipped` lines (nothing when all files are
skipped). I/O failures use the existing JSON/human error format.

Updated `README.md` with `init` in the Usage list, a "Bootstrap a project"
section covering `cabi init` plus manual `AGENTS.md` and `docs/plans/` setup,
and the no-overwrite guarantee.

Extended `tests/cli.rs` with init coverage for an empty directory, JSON and
human output, idempotent reruns, partially existing files, and I/O error
propagation. Extended `tests/docs.rs` for the README bootstrap documentation
and added `init` to the documented subcommand lists.

## Challenges and deviations

No deviations from the plan. The first human partial-init test asserted output
after both files existed; it was corrected to exercise a fresh directory with
one existing file. The README no-overwrite sentence was kept on one line so the
docs test can match the phrase directly.

## Verification

* `cargo fmt --check`
* `cargo clippy --all-targets -- -D warnings`
* `cargo test` — all suites pass.
* `cargo run -- validate` — `{"valid":true}`.

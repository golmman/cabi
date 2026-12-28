# I24/plan1 — Report

## Summary

Default `cabi list` now prints an aligned markdown table with columns `id`,
`priority`, `title` and `status` and no tags. `--json` output is unchanged and
still includes tags in file order.

## Changes

* `src/cli.rs`: added markdown table formatting for default `list` output,
  computing aligned column widths across the header and all rows with a minimum
  width of three characters so separator rows line up. Empty backlogs still
  print nothing.
* Escaped `|` characters in cells and replaced newlines with spaces so titles
  cannot break the table.
* Added CLI tests for aligned table output without tags, empty-backlog
  behavior, proposed `null` priority rendering, long values and pipe/newline
  escaping.

## Challenges and surprises

* Markdown separators require at least three dashes; the initial formatter
  allowed narrower columns and therefore misaligned header/separator borders.
  Widths now start at three characters for every column, keeping the whole
  table visually aligned.

## Verification

* `cargo fmt --check` — passed.
* `cargo clippy --all-targets -- -D warnings` — passed.
* `cargo test` — all 125 tests pass.
* `cargo run -- validate` — `valid`.

# I24/plan1 — Show cabi list as aligned markdown table

## Goal

Render default `cabi list` as an aligned markdown table without tags.

## Steps

1. In `src/cli.rs`, format default `list` output as a markdown table with
   header columns `id`, `priority`, `title` and `status`.
2. Compute column widths across the header and all rows (minimum three
   characters for markdown separator alignment) and pad every cell so header,
   separator and rows line up.
3. Escape `|` in cells and replace newlines with spaces so table structure is
   not broken; keep proposed items' priority as `null`.
4. Keep an empty backlog printing nothing in default mode and keep `--json`
   output as a JSON array in file order including tags.
5. Update README and tests, including alignment, no-tags and escaping cases.

## Verification

* Default `cabi list` prints an aligned markdown table with no tags column or
  tag values.
* Empty backlog prints nothing in default mode and `[]` with `--json`.
* JSON list output still includes tags and preserves file order.
* Formatting, lints, tests and validation pass.

## Out of scope

Adding filters, sorting, extra table columns, or changing JSON list output.

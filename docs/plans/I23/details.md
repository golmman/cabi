# I23 Make human output default and add --json

Make human-readable output the default for all `cabi` commands and errors, and
provide the global `--json` flag for compact JSON output. Remove the old
`--human` flag.

Scope:
* Default output becomes what `--human` previously produced.
* `--json` (before or after the subcommand) selects compact JSON on stdout and
  JSON errors on stderr.
* Update README, AGENTS, CLI help and tests for the new default and flag.

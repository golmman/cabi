# I0 Scaffold Rust crate and clap CLI skeleton

Create the `cabi` Rust binary crate (version `0.1.0`, edition 2024, single
crate, GPL-3.0 per LICENSE, English only) with `clap` defining subcommands:
`validate`, `next`, `read <id>`, `list`, `transition <id> <status>`, `schema`.

* Default output is JSON; the global `--human` flag selects human-readable
  output. `-h`/`--help` stays reserved for help.
* Paths are fixed: `docs/cabi_backlog.jsonl` and `docs/cabi_archive.jsonl`
  relative to cwd.
* Each command's plan includes unit/integration tests; state is clean and
  tested after every plan execution.
* No separate testing backlog item: tests are folded into each item's plan.

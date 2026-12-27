# I0 Scaffold Rust crate and clap CLI skeleton

Create the `cabi` Rust binary crate with `clap` defining subcommands:
`validate`, `next`, `read`, `list`, `transition`, `schema`.

* Default output is JSON; the `--human` flag selects human-readable output.
  Leave `-h`/`--help` for help.
* Each command's plan includes unit/integration tests; state is clean and
  tested after every plan execution.
* No separate testing backlog item: tests are folded into each item's plan.

# I0/plan1 — Crate scaffold and CLI skeleton

## Goal

A compiling `cabi` binary whose clap CLI parses all subcommands and the global
`--human` flag, with tests; command behavior is stubbed for later items.

## Steps

1. `Cargo.toml`: package `cabi` `0.1.0`, edition 2024, license `GPL-3.0-only`,
   single binary crate. Dependencies: `clap` (derive feature), `serde` (derive),
   `serde_json`. Add `.gitignore` with `/target`.
2. `src/main.rs`: parse CLI, dispatch, exit non-zero on errors.
3. `src/cli.rs`: `Cli` (derive `Parser`) with global `--human` flag and
   subcommands:
   * `validate`
   * `next`
   * `read <id>`
   * `list`
   * `transition <id> <status>`
   * `schema`
   Each handler is a stub returning a clear "not implemented" error (exit 1).
4. `tests/cli.rs` (using `env!("CARGO_BIN_EXE_cabi")` and `std` only):
   * `--help` succeeds and lists all six subcommands.
   * `--human` is accepted both before and after a subcommand.
   * `read I0`, `transition I0 doing`, `schema`, `list`, `next`, `validate`
     parse and reach the stub (exit 1, message mentions not implemented).
   * unknown subcommand / missing args fail with exit code 2 (clap usage error).

## Verification

* `cargo fmt --check` (or `cargo fmt` then check)
* `cargo clippy --all-targets -- -D warnings` if clippy is installed
* `cargo test` passes
* `cargo run -- --help` shows JSON-by-default docs and all subcommands

## Out of scope

Storage, validation logic, real output, schema generation, state handling.

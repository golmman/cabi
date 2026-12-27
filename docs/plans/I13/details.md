# I13 Document install, upgrade and uninstall

Add an Installation section to `README.md`:
* Primary install: `cargo install cabi` (requires a Rust toolchain).
* Development/local: `cargo install --path .` or `cargo install --git <repo>`.
* Upgrade: rerun `cargo install cabi`.
* Uninstall: `cargo uninstall cabi` (or remove the binary) — no uninstall script.
* Note the cargo-dist generated installer if published (I11).

Extend `tests/docs.rs` so the documented install section stays present.
No code changes.

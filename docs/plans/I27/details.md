# I27 Prepare 0.5.0 release

Prepare the local 0.5.0 release after I23-I26 are complete: bump the crate
version, refresh `Cargo.lock`, verify formatting/lints/tests/validation/schema
and package contents, commit and create annotated tag `v0.5.0`, and write
release notes. The user performs the actual `cargo publish` and any remote
push/release steps.

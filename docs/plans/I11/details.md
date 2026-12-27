# I11 Set up cargo-dist release workflow

Use cargo-dist (the `dist` tool) to build and publish tagged GitHub Releases:
prebuilt binaries, checksums, and the generated install script, from one config.
Tag-triggered (`v*`) release workflow; no hand-written scripts.

Decisions:
* cargo-dist chosen over a hand-written install script.
* No hand-written uninstall script: the binary is stateless, so uninstall is
  removing the binary (`cargo uninstall cabi` or `rm`); document that in I13.
* Pragmatic/idiomatic defaults: cargo-dist's default targets and install dirs,
  no custom platform matrix unless needed.
* For now the supported install path stays `cargo install cabi` (Rust toolchain
  only); the generated installer and binaries are published artifacts that can
  be promoted later in I13.

Tests folded into the item: verify the generated workflow config and that a
dry run / CI build succeeds.

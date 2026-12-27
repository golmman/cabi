# I11 Set up cargo-dist release workflow (deferred)

Deferred until users without a Rust toolchain need a prebuilt-binary install.
For now the supported install path is `cargo install cabi` from crates.io (I10).

Revisit options:
* cargo-dist (`dist`): generates the tag-triggered GitHub Actions release
  workflow, default target matrix, checksums, generated install script and
  optional completions/man pages/Homebrew formula.
* Hand-written GitHub Actions workflow: build matrix, archives, `SHA256SUMS`,
  upload to the GitHub Release; optional small `install.sh`.
* `cargo-binstall` compatibility comes free if release asset naming matches.

Decisions:
* No hand-written uninstall script: the binary is stateless, so uninstall is
  removing it (`cargo uninstall cabi` or `rm`).
* An install script only matters once prebuilt binaries exist; cargo-dist
  generates it rather than us maintaining one.

Demoted to the bottom of the backlog with tag `later`; renumber when picked up.

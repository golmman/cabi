# I30/plan1 — Audit project and clarify user-facing documentation

## Goal

Review and clean up the project before 0.6.0, ensuring user-facing docs and
intent are clear and consistent with the read-only CLI.

## Steps

1. Audit docs as a user:
   * read `README.md`, `PRD.md`, `AGENTS.md` and `CHANGELOG.md` end to end;
   * check terminology, links, examples, config/defaults, validation rules and
     output descriptions against actual behavior;
   * remove stale references to `init`, `transition` or old paths and improve
     unclear sections.
2. Audit code and tests: module structure, error messages, schema consistency,
   test coverage and any leftover dead code or stale comments.
3. Audit repository/package hygiene: tracked files, `.gitignore`,
   `Cargo.toml` metadata/exclude list, `docs/schema.json`, backlog/plans
   consistency.
4. Fix small issues found; record findings, fixes, risks and follow-ups in
   `docs/plans/I30/report1.md`.
5. Run formatting, clippy, tests, validation and schema diff checks.

## Verification

* Docs are internally consistent and understandable to a new `cabi` user.
* `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass.
* `cargo run -- validate` reports `valid` and `cargo run -- schema` matches
  `docs/schema.json`.
* Report records findings and any remaining follow-up items.

## Out of scope

Release version bump, changelog release entry, packaging dry-run/tag (I31).

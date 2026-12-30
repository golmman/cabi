# I30 Audit project and clarify user-facing documentation

Perform a general project review, audit and cleanup for the 0.6.0 release, with
emphasis on whether the documentation and intent are clear from the viewpoint
of a user of `cabi`.

Scope:
* Review `README.md`, `PRD.md`, `AGENTS.md` and `CHANGELOG.md` for clarity,
  consistency and stale content after the read-only CLI change and PRD
  promotion. Check that a new user can understand what `cabi` is, what it is
  not, how to install it, how to set up files manually, how to inspect/validate
  the backlog, and how agents should edit it.
* Check code quality, architecture, CLI behavior, error messages, schema and
  test coverage; fix small issues found.
* Check repository hygiene and packaging metadata/exclusions, and verify the
  backlog/plans/reports are consistent.
* Record findings, fixes, remaining risks and follow-up items in the report.

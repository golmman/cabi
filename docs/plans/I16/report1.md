# I16/plan1 — Report

Implemented the optional `docs/cabi_config.json` config with `issue_prefix`
defaulting to `I`.

## Challenges and surprises

* Validation must keep checking uniqueness, placement, priorities, titles and
  sorting when the config is invalid, while skipping id format checks to avoid
  misleading mismatch noise. Implemented via an internal optional-prefix path;
  `validate_files` keeps using the default `I` prefix for library callers.
* Config read errors include non-`NotFound` I/O failures (verified by placing a
  directory at the config path).

## Deviations

* None. `tests/validate.rs` gained a cwd guard to exercise `validate_default`
  config loading directly; CLI tests cover runtime error behavior.

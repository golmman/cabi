# I16 Add config file for issue id prefix

Add an optional per-project `cabi` config so projects can customize the issue id
prefix. The default prefix stays `I`, so existing projects and backlog files
need no migration.

Config:
* Path: `docs/cabi_config.json`, alongside the backlog and archive files.
* JSON object with one setting for now: `{"issue_prefix":"I"}`. Unknown fields
  are rejected.
* `issue_prefix` defaults to `"I"` when the file or the field is missing.
  Accepted values are non-empty strings containing only ASCII letters, digits,
  `-` or `_`.
* The config is optional and hand-written; `cabi init` does not need to create
  it. Document the file and default in README/AGENTS.
* Malformed config or read errors are reported as validation errors by
  `cabi validate` and as runtime errors by commands that load backlog/archive
  files. `cabi init` and `cabi schema` do not need the config.

Ids:
* Item ids are `<prefix><digits>` with no leading zeros in the integer, e.g.
  `<prefix>0`, `<prefix>1`, matching the current `I0` format when the default is
  used.
* `validate` checks ids against the configured prefix; id uniqueness across
  backlog and archive stays unchanged.
* `read` and `transition` use the configured prefix. Changing the prefix does
  not rename existing items; update ids by hand.
* Update tests for the default prefix, a custom prefix, invalid config and
  mismatched ids, and adjust schema/README id wording so `I` is described as
  the default prefix rather than the only one.

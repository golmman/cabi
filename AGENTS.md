# AGENTS.md

Instructions for AI coding agents working on `cabi`.

## Project

`cabi` is a minimalistic backlog item system for human/AI collaboration.
The specification lives in `docs/notes/prd.md`. Notes in `docs/notes/` are the
user's and may be ignored except for the PRD.

## Backlog

* The backlog is stored in `docs/cabi_backlog.jsonl`, completed items in
  `docs/cabi_archive.jsonl`.
* Maintain it with `cabi validate`, `cabi next`, `cabi read`, `cabi list` and
  `cabi transition` once the tool is available. Before that, edit the JSONL
  files carefully by hand.
* Never reuse an item id. Use the next unused id (`I0`, `I1`, ...).
* Keep priorities unique integers; lowest number is highest priority, `0` is
  next, and priorities can be recycled (renumber as needed).
* Status is one of `todo`, `doing`, `blocked`, `done`.
* Keep items short: the backlog is a ledger, not a detailed spec. Store details
  in `docs/plans/<itemid>/`.
* Validation rules include: valid JSON/JSONL, only the specified fields (`id`,
  `priority`, `title`, `status`, `tags`, with `tags` defaulting to `[]`), unique
  sequential ids from `I0`, unique priorities in the backlog, valid statuses,
  `done` only in the archive, title at most 60 chars, and `blocked` items never
  at priority 0.
* CLI output is JSON by default; `--human` selects human-readable output.

## Item directories

For each item create `docs/plans/<itemid>/` containing:

* item details,
* one or more implementation plans named `plan<N>.md`,
* a report `report<N>.md` for each implemented plan, recording challenges,
  surprises and deviations from the plan.

At least one plan is required per backlog item.

## Sessions

A session is one of:

* **Refinement**: add and refine backlog items.
* **Drafting**: draft one or more plans.
* **Execution**: verify a plan, implement it, then create its report.
* **Brainstorming**: align with the user on goals.

Rules:

* At most one plan may be implemented per execution session.
* Update the backlog as needed in any session.
* Keep sessions and plans short.
* Fold tests into each item's plan; keep the project clean and tested after
  every plan execution.

## Commits

Keep commit messages short; details belong in `docs/`, not in commits, e.g.:

* `refine backlog items I6, I2`
* `draft I0/plan1`
* `execute I0/plan1`
* `brainstorm with the user about unit tests`

## Working style

* Validate the backlog with `cabi validate` after edits and fix errors.
* Prefer small, focused plans and incremental commits.
* Document behavior in `docs/` and in README usage sections.

# I3 Implement list and read commands

* `list`: all items in the backlog as a JSON array by default; `--human` gives
  simple labeled text, one block per item.
* `read <id>`: item from backlog or archive (including `done`) as a JSON object;
  `--human` gives labeled fields.
* Unknown id / missing file: JSON error on stderr, non-zero exit.
* No modification. Tests folded into the plan.

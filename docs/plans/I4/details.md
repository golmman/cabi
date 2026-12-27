# I4 Implement next command

* Always returns the priority 0 item from the backlog.
* The priority 0 item may have status `doing` (work split across sessions) or
  `todo`, never `blocked`.
* JSON by default, human-readable with `--human`; no modification.
* Tests folded into the plan.

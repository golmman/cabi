# I4 Implement next command

* Always returns the priority `0` item from the backlog as a JSON object;
  `--human` gives labeled fields.
* The priority `0` item may be `todo` or `doing`; never `blocked`. Errors if
  the backlog is empty or has no priority `0` item.
* No modification. Tests folded into the plan.

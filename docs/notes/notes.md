Project goal: implement `cabi` as described here: `docs/notes/prd.md`

**AI Agent collaboration**

* the ai coding agent runs in a fedora sandbox
* the ai coding agent is encouraged to modify the sandbox as needed
* the user keeps notes in `docs/notes/`, ai agents can ignore these
* all code and documentation is written by ai agents
* humans may read and steer via prompts
* work is planned in a backlog maintained by agents
* for each backlog item:
  * create a directory `docs/plans/<itemid>/` where a plans, reports and item details belong
  * split the backlog item into multiple implementation plans `plan<N>.md`
  * at least one plan per backlog item
  * after each implementation a `report<N>.md` is created, which records challenges, surprises and deviations from the plan
* a session can be one of
  * Refinement: add and refine backlog items
  * Drafting: draft one or more plans
  * Execution: verify plan, then execute it, create report
  * Brainstorming: goal alignment with the user
* at most one plan must be implemented during an execution session
* update the backlog as needed in either session type
* try to keep sessions and plans short
* keep commit messages short, documentation is done in `docs/` not in commit-messages, e.g.:
  * `refine backlog items I6, I2`
  * `draft <itemid>/plan(s)`
  * `execute <itemid>/plan(s)`
  * `brainstorm with the user about unit tests`

**Goals of this session**

* create `AGENTS.md` and `README.md`
* prepare a backlog according to the specification `docs/notes/prd.md`
* propose the first items
* discuss and align the goals

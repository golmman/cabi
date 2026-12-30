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

---

Draft or validate+execute the next plan of the next `cabi` backlog item.

---

 Questions to align on before drafting plans
 1. Output format: human-readable tables/JSON? I'd suggest plain human-readable by default, and validate errors on stderr with non-zero exit. Should list/read emit JSON for scriptability  (or add --json)?
 2. next semantics: "highest priority item" — strictly priority 0, or lowest-priority-number item even if status is doing/blocked? Proposal: return lowest priority among todo/doing? Or strictly priority 0 per PRD wording.
 3. Validate rules: proposal: unique ids across backlog+archive, sequential ids starting I0, unique priorities in backlog, done only in archive, non-done only in backlog, valid status, archive sorted/append-only not required. Anything to add/remove?
 4. Schema exposure: PRD lists no schema command. Options: generate docs/schema.json via a test/build helper, or add a cabi schema subcommand (deviates from CLI list). Preference?
 5. transition: allowed transitions — any status change? Does todo -> done go directly to archive, and should done items be readable via cabi read? Proposal: same status or invalid transitions rejected, doing -> done and todo -> done both allowed? Or enforce flow?
 6. Should I7 be a separate item or tests folded into each item's plan?

proposed items are mostly fine. for I7 see answer 6.
Please add an item for a project wide audit/review: clean code, robust architecture, test pyramid, consistent and up to date documentation and collaboration rules.

Answers:
 1. json output default, human readable via `-h` flag
 2. `next` should always show the prio 0 item. a `doing` item can be next as the work may be split over multiple sessions. a `blocked` item must never have prio 0, it must have its prio adjusted or status changed.
 3. good list, but also add: rules of answer 2; json/jsonl validation; all specified fields are used (tags default is empty array); no extra fields other then the specified ones are used; title has not more than 60 chars;
 4. add `cabi schema`
 5. all transitions allowed. `done` readable via `cabi read`. `done` -> any moves the item from the archive to the backlog. any -> `done` moves it from the backlog to the archive
 6. fold it into each item's plan. we want a clean and tested state after each plan execution.

---

Perform a review: how much have we drifted from the original PRD `docs/notes/prd.md`?

---

Refinement session.

**New features**
* config file
  * issue prefix, default: "I"
* new state "proposed"
  * intended use: vague ideas, stretch goals
  * "proposed" items alwasy have priority `null`
  * if an item has priority `null` it must be in status "proposed"

**Cleanup**
* check crate publishs and close related items accordingly

---

Before we continue with I18, add a new item where we perform a thorough project audit, review and cleanup.

---

Refinement session.

* set I11 and I12 to "proposed" status 
* check state of I18
* new item: `cabi next` show

---

Add a section for a proposed workflow with `cabi`.

* general flow
  * human describes their goals, prompts the agent
  * agent adds and refines backlog items via file edits
  * agent stores detailled backlog item descriptions, goals, etc. separately
  * agent validates backlog and archive files via `cabi validate`, errors are fixed
  * human inspect the state of the backlog via `cabi read`, `cabi list`, `cabi next`
  * agent implements an item or parts of it
  * agent transitions item status via `cabi transition`
* collaboration rules
  * the ai coding agent runs in a sandbox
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

---

New proposed features:

* config
  * path and filename for `cabi_backlog.jsonl`, `cabi_archive.jsonl` and `cabi_config.json`
    * default: `docs/` with the given names
  * path for plans, default `docs/plans/<itemid>/`
* validate paths and names
  * an item must have at least a short `<itempath>/<itemid>/details.md`

---

Todos for Release 0.5.0

* make `--human` behaviour the default, `--json` for json output
* `cabi list` shows a markdown table with aligned columns
  * shows no tags
* add changelog file
* general project review, audit, cleanup
* publish preparations (actual publish is done by user)

---

I don't like that we are currently giving some edit capabilities in the cli but expect the agent to edit the backlog with other tools where needed.
In my opinion we should have a clearer stance here.

I am torn between two ways forward:
1. Make the `cabi` cli a read only tool and remove the `transition` and `init` commands and make it explicit for the agent instruction that they are supposed to edit "manually"
2. Add full backlog edit capabilities into the `cabi` cli, manual edits are then discouraged

I feel like path 1 is clean and little effort, path 2 being a larger future milestone.

I am curious to here your opinion. Help me decide.

---

Sounds good. Let's prepare a release 0.6.0 then.

In addition to your suggestions we should:
* promote the "drafty" `docs/notes/prd.md` to a proper `PRD.md` in the root dir
* general project review, audit, cleanup
  * emphasis: is the documentation and intent clear from the viewpoint of a user of `cabi`?
* publish preparations and handoff (actual publish is done by user)

Please prepare item(s) / plan(s) as necessary so we can start drafting / execution in the next session.

---

Brainstorming session:

Feedback from a user:

> The plan's disposable-fixture list expected a priority gap to fail
> validation. In the released 0.6.0 binary/source, `cabi validate` enforces
> priority uniqueness, ascending order and priority `0` when prioritized items
> exist, but **not** contiguous numbering: a `0, 2` backlog validates with
> `valid`, while an unsorted `1, 0` backlog fails with
> `backlog is not sorted by priority ascending: priority 0 follows 1`.
> Contiguity remains a repository workflow rule maintained by hand (documented
> explicitly in `AGENTS.md`); all documented manual-edit rules and validation
> expectations were recorded accordingly.

I propose we improve the `validate` command.
Since we transitioned to a read-only workflow in 0.6.0 the user is now fully responsible for maintaining the backlog
while `cabi` should then be expected to give strict enforcement checks for the correctness of the archive, backlog and config.

What do you think?

---

I follow your proposals except for one: plan directories without a `plan<N>.md` are fine.
Reasoning: Refinement sessions can add items without plans (but with `details.md`). Plans are usually drafted in separate sessions. So it is valid to have a backlog state with a plan directory without a plan file. It must have a `details.md` though.

Let's prepare a release 0.7.0 then.

In addition to your suggestions we should:
* update the PRD with the updated intentions and expectations
* general project review, audit, cleanup
* publish preparations and handoff (actual publish is done by user)

Please prepare item(s) / plan(s) as necessary so we can start drafting / execution in the next session.


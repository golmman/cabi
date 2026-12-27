**cabi - coding agent backlog items**

Minimalistic backlog item system for use with ai coding agents.
Humans read and instruct, agents keep the backlog up to date.

**Premise**

In most phases of a long running ai/human software engineering collaboration a
detailled insight by the human is not necessary. The human needs to maintain a
high level overview and needs to steer if necessary. Understanding the details
is not necessary most of the time for the human.
Agents need a way to communicate their next proposed steps to humans without
overwhelming them with details.

**Requirements**

* goals
  * for humans
    * improve visibility and understandabilty of the high level direction of the project
  * for agents
    * increase horizon of planning
    * improve structure of work
    * improve communication of the directions to humans
    * allow session persistent backlog state
* intended workflow
  * human describes their goals, prompts the agent
  * agent adds and refines backlog items via file edits
  * agent stores detailled backlog item descriptions, goals, etc. separately
  * agent validates backlog and archive files via `cabi validate`, errors are fixed
  * human inspect the state of the backlog via `cabi read`, `cabi list`, `cabi next`
  * agent implements an item or parts of it
  * agent transitions item status via `cabi transition`
* storage
  * jsonl files
  * `docs/cabi_backlog.jsonl`: holds the backlog items
  * `docs/cabi_archive.jsonl`: holds the done items
* cli
  * validate: check rules, correctness and formatting of backlog and archive files, no modification
  * next: return the highest priority item which is next in line to be implemented, no modification
  * read: return an item from backlog or archive by its id, no modification
  * list: return all items in the backlog, no modification
  * transition: change item status, when "done" moves the item to the archive
* columns
  * priority: integer, lowest number indicates highest priority, the item with priority 0 is the next item to be implemented, unique, reusable
  * id: prefixed with "I" then integer counting up, initial issue is "I0", unique, not reusable
  * title: short issue title
  * status: one of
    * todo
    * doing
    * blocked
    * done
  * tags: used to classify and filter issues by milestone, type etc.
* tech stack
  * rust ecosystem
  * serde: json de-/serialization
  * clap: cli
  * schemars: jsonl schema documentation
* documentation
  * self explanatory
  * summary and intended usage for humans
  * instructions for ai agents
* non-goals
  * detailed issue descriptions, dates, assignees, dependencies, etc
    * the backlog is a simple ledger
    * issue details are supposed to be stored separately
  * issue list, filter, deletes, updates
    * agent is encouraged to use `grep`, `sed`, `jq`, etc. on the files if necessary

---

 Questions to align on before drafting plans
 1. Output format: human-readable tables/JSON? I'd suggest plain human-readable by default, and validate errors on stderr with non-zero exit. Should list/read emit JSON for scriptability  (or add --json)?
 2. next semantics: "highest priority item" — strictly priority 0, or lowest-priority-number item even if status is doing/blocked? Proposal: return lowest priority among todo/doing? Or strictly priority 0 per PRD wording.
 3. Validate rules: proposal: unique ids across backlog+archive, sequential ids starting I0, unique priorities in backlog, done only in archive, non-done only in backlog, valid status, archive sorted/append-only not required. Anything to add/remove?
 4. Schema exposure: PRD lists no schema command. Options: generate docs/schema.json via a test/build helper, or add a cabi schema subcommand (deviates from CLI list). Preference?
 5. transition: allowed transitions — any status change? Does todo -> done go directly to archive, and should done items be readable via cabi read? Proposal: same status or invalid transitions rejected, doing -> done and todo -> done both allowed? Or enforce flow?
 6. Should I7 be a separate item or tests folded into each item's plan?

Answers:
 1. json output default, human readable via `-h` flag
 2. `next` should always show the prio 0 item. a `doing` item can be next as the work may be split over multiple sessions. a `blocked` item must never have prio 0, it must have its prio adjusted or status changed.
 3. good list, but also add: rules of answer 2; json/jsonl validation; all specified fields are used (tags default is empty array); no extra fields other then the specified ones are used; title has not more than 60 chars;
 4. add `cabi schema`
 5. all transitions allowed. `done` readable via `cabi read`. `done` -> any moves the item from the archive to the backlog. any -> `done` moves it from the backlog to the archive
 6. fold it into each item's plan. we want a clean and tested state after each plan execution.


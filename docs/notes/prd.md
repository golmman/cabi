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


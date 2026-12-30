# I33 Update PRD and docs for strict validation

Align the specification and user/agent documentation with the 0.7.0 strict
validation expectations and clarify the workflow around plans.

Scope:
* Update `PRD.md` to state the tightened validation rules and their scope:
  * prioritized backlog priorities are contiguous from `0` through `n-1`;
  * archive priorities are historical and exempt from ordering, uniqueness
    and contiguity rules;
  * titles must be non-empty/non-blank and at most 60 characters;
  * backlog and archive must be regular files and the selected config path
    must not collide with them;
  * IDs enforce format and global uniqueness only, not ordering or
    contiguity; “never reuse” remains a manual workflow rule;
  * every item requires `details.md`, while `plan<N>.md` files are optional in
    a valid backlog state and are typically drafted in separate sessions.
* Update `AGENTS.md` manual-editing and validation rules to match: priority
  contiguity, blank titles, regular files, config path collisions, ID
  limitations, and the clarification that items may exist with only
  `details.md` before plans are drafted.
* Update `README.md` validation, manual-edit and item-directory sections so
  users understand what is enforced, what remains manual, and that refinement
  can leave plan directories without plan files.
* Update documentation tests in `tests/docs.rs` to cover the clarified terms
  and constraints without overfitting brittle wording.

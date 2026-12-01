# 0017: the floor's refusal covers every git that could not be run; resolve's refusals as built

- Date: 2026-11-30
- Decided by: Designer-Mortar, on cli's kxxmnqnv rework (Coord-cli #6587; Orc #6590).
- Spec changed:
  - SPEC-cli 01 Folder context. The refusal for a git that could not be run now covers all three cases gitio gives
    as one: no git file on an absolute PATH entry, one that did not start, or one that did not answer in time. Its
    next step reads: put a working git 2.46 or newer first among PATH's absolute entries. Both floor refusals end
    with `mr <verb>` again, the subcommand included for `folder` and `guard` (`mr guard install`; cli #6652,
    Orc #6654).
  - SPEC-cli 03. join's Conflicted, resolve's first run and resolve's markers-left answers are exit 1; the move
    refused over an outside edit is exit 3. resolve's refusals from join, with their next steps, are listed; one
    of them is the pathless refusal (SPEC-join WO-join-3). No paused join gives `next: mr join`.
  - ACCEPT 00-index and 03-kill. The drive puts the kill shim's folder before its own PATH; it does not call
    `path_with_first`.

## Why
- **One answer, three causes.** ccvcslib answers Unavailable when it finds no git, when the git it found does not
  start, and when a bounded run does not finish in time. gitio gives all three as "git could not be run", with no
  code. ADR 0016's text named only the first cause. Its next step, "put the folder on PATH as an absolute path", was
  wrong when the folder already is absolute. The new text names where Mortar looks and the three causes, and gives one
  step that fixes each: a working git first among the absolute entries.
- **Name the verb.** "repeat the command" leaves the reader to work out the command. cli knows the verb, and every
  other next step names `mr <verb>` (SPEC-cli 01, Arguments). For `folder` and `guard` the verb includes the
  subcommand, as SPEC-cli 01 already calls `mr guard install` and `guard status` verbs (Operation key): a next step
  of `mr guard` is a usage error, not a step.
- **03's exit numbers were older than the exit table.** SPEC-cli 01's table (S-71) gives 1 to a conflict and 3 to a
  refusal, and cli builds exactly that. 03 still said 2 for a conflict and 1 for the refused move, as it did when
  the spec moved into the repository (a4b4ebc7). Those two lines were never right; the table governs.
- **resolve's refusals are listed** because 03 already lists resolve's other answers with their next steps. The
  pathless one is new with ADR 0014, and its step cannot be "put a file at that path" when no path is named.
- **ACCEPT names what the drive runs** (ADR 0010). The drive builds its child's PATH itself, with the shim folder
  before the world's PATH (`crates/cli/tests/accept/world/world_killed.rs:30-31`), not with `path_with_first`. The
  first-call and verb shims belong to cli's own kill tests, not to the drive, so ACCEPT does not name them.

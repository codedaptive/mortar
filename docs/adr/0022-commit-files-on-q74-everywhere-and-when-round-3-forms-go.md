# 0022: commit-files on q74 in every folder, and when round 3's old forms go

- Date: 2026-11-30
- Decided by: Designer-Mortar, on Wuji-2 round 3 step B (Orc #6768; WO-cli-round3-b, WO-gitio-round3-b).
- Spec changed:
  - SPEC-cli 06, commit-files: the integration folder calls land's `commit_files_with_commit_hooks`. The clause
    naming the step-1 `commit_files_with_hooks` until cli moves is gone.
  - SPEC-land 03: the step-1 `commit_files_with_hooks` has no caller outside land after step B; land removes it in
    step C.
  - SPEC-gitio, Step 2: a new bullet says when each old form goes. `snapshot_tree`, `tree_with_paths` and
    `tree_with_paths_typed` go in step B. The step-1 `commit_hooks`, `HookRefusal` and their runner pieces,
    `Git::run`, `program`, `env` and `Worktree.locked` go in step E.
- Not changed: SPEC-cli 01 "Output" and SPEC-cli 06 "Hooks" already give every commit-files refusal the same form
  as every other verb's (hook, code, one output). Step B makes the integration folder true to them.

## Why
- **cli's integration commit-files was the last outside caller.** At develop b4375372 the step-1
  `commit_files_with_hooks` is called by cli's `run_commit_files_integration.rs:58` and otherwise only by land's own
  tests (CodeGraph). Once cli moves, the integration folder's hook refusal reads as save, squash and a zone folder's
  do. That ends the gap ADR 0012 recorded under "What is not yet so", which Kong noted against SPEC-cli 01
  (#6459).
- **The spec states the end state; the step bullet keeps it true on the way.** SPEC-gitio said these forms "go"
  with no round, so a form still on develop read as a gap (Kong's open note against SPEC-gitio, which asked for
  the round to be named). Naming the step at which each goes keeps the text true at every step.
- **Three gitio forms go early.** Since step A, nothing outside gitio calls `snapshot_tree`, `tree_with_paths` or
  `tree_with_paths_typed`: their only callers at b4375372 are gitio's own tests (CodeGraph). The rest of step E
  still has callers: land's and snapshot's step-1 hooked forms (steps C and D), the test fixtures that use
  `Git::run`, `program` and `env`, and folders' tests that name `Worktree.locked`.

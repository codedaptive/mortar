# 0020: land's hooked commit-files and squash forms on q74, as built

- Date: 2026-11-30
- Decided by: Designer-Mortar, on land's Wuji-2 round 3 step A (zone/land 4933d108; WO-land-round3-a return,
  Orc #6673; lands with step A, Kong #6674, Orc #6676).
- Spec changed:
  - SPEC-land 03. The commit-files section is `commit_files_with_commit_hooks`, refusing with
    `HookedCommitFilesCommitError::{CommitFiles(CommitFilesError) | Refused(gitio::HookedCommitRefusal)}`. A hook
    killed by a signal gives 128 plus the signal. snapshot's Paths(e) arrives as CommitFiles(CommitFilesError::Paths(e)).
    The step-1 `commit_files_with_hooks` stays only until cli's `mr commit-files` moves, then goes. The section's
    other mentions in 03, and SPEC-land 07-bisect and SPEC-cli 06, name the new form; SPEC-cli 06 also names the
    step-1 form cli calls until it moves.
  - SPEC-land 01. `squash_with_commit_hooks` is land's only squash form; the step-1 `squash_with_hooks` and
    `HookedSquashError` are gone.
  - SPEC-snapshot WO-snapshot-5. `commit_paths` lists its failure, `CommitPathsFailure::{Paths | HookRefused}`, as
    its "Commit hooks" section already did, and names `commit_files_with_commit_hooks` as land's wrapper.

## Why
- **Names as built** (as ADR 0010 did for snapshot and squash). land put the q74 form beside the step-1 one rather
  than changing the step-1 form in place, so cli can move in its own step. The section under the old name already
  described the q74 behaviour; 03:67's "Refused(HookedCommitRefusal)" was not true of the step-1 form, which
  refuses with gitio's step-1 HookRefusal.
- **The old form is named only as going.** The spec states the end state. Naming the step-1 form once, as one that
  stays until its caller moves, keeps Kong and the lanes from reading its presence on develop as a gap.

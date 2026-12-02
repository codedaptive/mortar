# WO-land-7: name the squash that broke the suite

## bisect(git, refs, last_pass, failed, test_command, timeout) -> Culprit {commit, change_id: Option, zone: Option} | NotFound
- Candidates: `rev-list --first-parent last_pass..failed` on the origin branch, oldest first: each landing, and each
  commit-files commit on it (03, commit_files_with_commit_hooks), probed like any other commit (S-234).
- Wuji's own binary search (S-61): for each probe, a detached throwaway worktree at that commit (gitio
  worktree_add --detach, in the system temp dir as `wuji-bisect-<pid>-<n>`: the pid of the process running the
  search, and `n` counting that process's probes from 0), the caller's command run in it with the timeout and in
  its own process group (as S-37), exit 0 = pass. The worktree is removed after each probe, also on failure; a test
  that checks nothing is left behind looks for that prefix. On Windows
  the probe runs in a job object of its own instead, and a probe past its timeout has the whole job ended
  (SPEC-snapshot, SPEC-platforms On Windows 3, ADR 0029).
- No `git bisect` state is written in any folder or the store. No ref moves.
- Answers the first failing commit, with the change ID and zone from its squash's trailers (through the merge's
  second parent when the landing was a merge). failed passes, or last_pass fails: NotFound saying which.
- A probe that times out is a fail (not exit 0); the report says "timed out" for that probe (S-78).
- last_pass not on failed's first-parent line: refused before any probe, naming both commits (S-78).
- change_id and zone are each an Option: a commit with no squash trailers is still named as the culprit, and the
  report says it carries no squash trailers (S-78). A commit-files commit is such a commit: one parent, so it is read
  as itself, and a message with no Wuji trailers reads as all absent (oplog read_wuji_trailers), not as
  CulpritError::Trailers, which is only git failing or a malformed Wuji-Change-Id. It is named as itself, never
  as the landing below it: that landing passed when probed, so the committed files changed the outcome (S-234).
- Wuji picks no tests: the command is the caller's.

## Tests
ZUT: the search over a pass/fail table; reading the change ID from a fast-forward and a merge landing; a one-parent
commit with no trailers named with neither (S-234).
RIT (Nagatha; S-135): five landings, the third breaks a script; bisect names it and leaves no worktree behind.

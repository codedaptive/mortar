# ACCEPT-5: disk (mission Done 5), only when Bob says

"On a copy of moot's repository, when Bob says: the size of a zone folder and a request folder against a full
checkout, the store counted once, and the time of a snapshot. The numbers go in the report."

- Runs only with `ACCEPT_MOOT_COPY=<path to a copy of moot's repository>`, set by Bob's word (mission line 64).
  Never against moot itself: the drive refuses a path that is not a copy it may write (it checks the path is not
  a registered team repository and makes its own worktrees only).
- Measures: a full checkout's size; `ccwuji folder zone` and `ccwuji folder request` folder sizes; `ccwuji disk`'s
  report (the store counted once); `ccwuji snapshot` wall time in a request folder after a small edit.
- Sizes are apparent bytes, the measure `ccwuji disk` reports (files_bytes), so the three compare; the report line
  says "apparent bytes" (S-164).
- The registered-repository refusal reads the team manifests in `ACCEPT_TEAMS` (a folder; defaults to codeteam-jj's
  teams folder). The copy needs HEAD on a branch. Each run makes its own zone with `ccwuji init --replace` and per-run
  names, since no verb removes a zone folder (S-164); a run leaves its zone and request branches, a snapshot ref and
  prunable worktree entries in the copy, which is thrown away after.
- These are measurements for Bob's report, not pass/fail checks: the step passes when every number was taken.

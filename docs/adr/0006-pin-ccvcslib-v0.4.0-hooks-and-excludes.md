# 0006: pin ccvcslib v0.4.0; commit hooks through q74, snapshot excludes through q57

- Date: 2026-11-29
- Decided by: Bob for the commit hooks (his answer to W4, 2026-11-29: ccvcslib's commit with hooks made Wuji's way,
  Wuji moves onto it); Designer-Mortar for the rest, on ccvcslib v0.4.0 (Ccvcslib-Orc #6081) and gitio's wave-3
  findings (Orc #5977).
- Spec changed: SPEC-gitio "Step 2" (the pin, what gitio is now, where ccvcslib's answer differs, the commit hooks
  and snapshot_tree bullets, two table rows) and "Commit hooks"; SPEC-land 01-squash and 03-land (hooks);
  SPEC-cli 02 (save hooks); SPEC-snapshot WO-snapshot-1, WO-snapshot-2 and "Commit hooks"; ACCEPT 00-index and
  03-kill (kills through testkit's PATH kill shims; where the drive sets the git config variables).

## Why
- **The commit hooks.** ccvcslib v0.4.0 answers q74 `commit_with_hooks` as Wuji's step-1 runner worked: a commit
  made from a tree with chosen parents, pre-commit and commit-msg run by git on a private index holding that tree,
  no working folder or ref touched. gitio's own runner goes, so gitio is no second git layer.
- **What callers see change.** q74 makes the commit before the caller's checks on the hooked message, where the
  step-1 runner answered a message and the caller committed after. So squash's Same and Unreadable, and a save
  whose commit-msg dropped or changed a Mortar trailer, now leave one unused commit object, unreachable; no ref and
  no op changes, and git's gc reaps it. A refusal now carries one output, stdout then stderr, because `git hook
  run` sends a hook's stdout to stderr (checked on git 2.56); a killed hook's code is 128 plus the signal.
- **The excludes.** q57 now leaves its excludes out while adding, as gitio's own runs did, in two literal kinds:
  a folder at any depth and one exact path. snapshot passes its build folders and its refused files in those
  kinds, and its pathspec forms go.
- **q2's non-UTF-8 paths.** ccvcslib answers them lossily and we did not ask for a change: such a path is rare,
  Mortar uses changed paths for the size cap, the formatter's list and an overlap report, and the cost is that the
  cap and the formatter pass over that one file. Recorded under "where ccvcslib's answer differs".
- **q39 and q46** now answer every commit and path git stores, as Wuji's Returns say, so nothing differs there.
- **ACCEPT.** ccvcslib runs the first `git` on `PATH` and takes no environment from its caller (ADR 0003), so a
  test kills Mortar through a shim first on its `PATH`. The acceptance text named the old shim
  (`write_git_kill_shim`) and its variables (`MORTAR_TEST_WORKER_PID`, `MORTAR_TEST_CRASH`). Its config line said
  the tests set `GIT_CONFIG_GLOBAL` and `GIT_CONFIG_NOSYSTEM`; it now says where they come from: make exports
  both, and the drive sets them again on the children it starts with a cleared environment, which make's exports
  do not reach.

# 0005: the guard judges core.hooksPath as written; step 2's op label, commit hooks and excludes as now decided

- Date: 2026-11-29
- Decided by: Designer-Mortar, on land's hand-back for WO-land-ccvcslib-w2 (land #6043), folders' and Orc's pick
  for the branch attach (Orc #5991), oplog's labelled transaction (Orc #6033), and Bob's answer to W4
  (2026-11-29).
- Spec changed: SPEC-land 06-guard (the core.hooksPath check); SPEC-oplog `apply` step (3); SPEC-gitio "Step 2"
  (the op label, the commit hooks and snapshot_tree bullets) and WO-gitio-1's variable list; SPEC-join WO-join-1
  (attr_check no longer named).

## Why
- **core.hooksPath as written.** gitio reads core.hooksPath through ccvcslib, which gives the value as written in
  the config, not as `git config --type=path` expands it. The check now decides on that value. It passes what git
  expands to one shared folder: an absolute path, a value starting with `~` (`~`, `~/`, `~user/`) and one starting
  with `%(prefix)/`. These are exactly the values the old rule passed as absolute after expansion, so no repository
  that passed before is refused now. One kind of value changes: `~user/` naming no user used to fail as a Git failure in
  the check. It now passes the check and fails as a Git failure at guard_install's first git read, still before
  anything is written. Checked on git 2.56: git cannot run any command in a repository with that value, so refusing
  it in the check would guard nothing more.
- **The branch attach carries no op label.** The guard decides only on the origin and integration branches and
  passes every other ref before reading its values (land `guard_decide.rs`), so a label on HEAD's attach changes
  nothing. folders' attach stays unlabelled, as before step 2.
- **oplog's transaction is labelled.** oplog's `apply` now passes its op label to gitio's `update_refs_labelled`, in
  place of the environment entry `op_git` added.
- **Commit hooks and snapshot excludes.** Bob answered W4: ccvcslib builds its commit with hooks Wuji's way, and
  Wuji moves onto it at ccvcslib's next tag. q57 excluding at the add, with snapshot's two kinds of exclude, was
  asked of team-ccvcslib in the same round, so the CCV-Q57 question for Bob was withdrawn. Until the pin moves, gitio
  keeps its own runs for both, as ADR 0004 and ADR 0003 left them.
- **WO-gitio-1's variable list** describes gitio's runner before step 2. ccvcslib now removes inherited git variables
  by its own list on every run, so the spec says so beside the old list.
- **attr_check** was dropped by ADR 0004; SPEC-join still named it.

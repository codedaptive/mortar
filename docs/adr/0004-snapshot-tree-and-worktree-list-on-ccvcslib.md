# 0004: snapshot_tree stays on gitio's own runs; worktree_list derives what q38 lacks

- Date: 2026-11-29
- Decided by: Designer-Mortar, on gitio's wave-3 preflight (Orc #5884). Whether ccvcslib's q57 is changed so
  snapshot_tree can move is Bob's (CCV-Q57).
- Spec changed: SPEC-gitio "Step 2": new bullets for snapshot_tree and worktree_list, and their table rows; the
  blob_bytes row dropped. SPEC-gitio-3: the blob_bytes half of the tree_entry row and the attr_check row dropped.

## Why
- **snapshot_tree.** q57 adds every file, then runs `rm --cached` on the excludes. Built that way, a tree in a
  repository that tracks `node_modules/` lacks `node_modules/` entirely. gitio's way (`add -A -- . ':!node_modules/'`
  after `read-tree <base>`) keeps HEAD's entries (both built in a throwaway repository on git 2.56). Moving snapshot
  onto q57 would make a save record the deletion of tracked files under every excluded path, and would hash and
  write any build output git does not ignore on every snapshot. Passing literal paths instead of globs, the
  preflight's pick, does not change either. Bob ordered that work never waits on a tool fix, so snapshot_tree goes
  around it and keeps the runs it has. The question of a ccvcslib patch, which can go in the same restart as W4, is
  his.
- **worktree_list.** q38 answers each working copy's root, revision and branch. Wuji's callers read `bare` and
  `prunable` only to skip folders that cannot be used, so gitio derives them from what is on disk and from the
  shared store, and `detached` from a missing branch. Asking ccvcslib for git's own flags would cost a release and
  change nothing the callers do. `locked` is dropped: no caller reads it.
- **blob_bytes and attr_check** are in the spec and not in the code, so the spec no longer names them.

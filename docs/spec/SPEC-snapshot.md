# SPEC snapshot (Designer-Mortar, 2026-11-13)

Governed by: feature list §1 ("snapshots at the end of every agent turn and before every gate"; `save`), §2
(formatting before a snapshot), §3 (build output never saved; size cap); 6-TO-FORGE §2 (temp index). Depends on
gitio, oplog. Ref form: S-19.

## WO-snapshot-1: take a snapshot
- No snapshot form takes a `Git`: each is given the folder, which must be the folder's top, and runs git there.
- `snapshot_folder(folder, &SnapshotTarget{zone, request, actor}, extra_folders, size_cap)`: the caller (cli, land)
  reads the folder record and passes the target; snapshot reads no folder record (S-23). The caller runs oplog
  recover and holds the lock around the call; snapshot takes none (S-25, S-16). gitio snapshot_tree_excluding from
  the folder's HEAD tree (`.gitignore` honoured; the folders `target`, `node_modules`, `.build` and the caller's
  `extra_folders`, each a folder name left out at any depth; SPEC-gitio "Step 2"). cli passes the config's
  `build_dirs` as that list. The folder's own index is untouched, and snapshot itself changes no file; only
  snapshot_folder_formatted's formatter (WO-snapshot-4) rewrites files, before the snapshot.
- If the tree equals the last snapshot's tree: nothing written, the existing one returned (repeat-safe).
- Otherwise commit_tree with parents [HEAD, previous snapshot if any], message `snapshot`, trailers
  Wuji-Request/Wuji-Zone; ref `refs/wuji/snap/<zone>/<request>` moved through oplog apply (S-19).
- `folder_saved_state(folder, &SnapshotTarget, extra_folders, size_cap) -> SavedState{saved, tree, refused}`: `saved`
  is whether the folder's current tree, built as snapshot_folder builds it with no formatter, equals its last
  snapshot's, false when there is no snapshot ref yet (S-23); `tree` is that tree; `refused` the files the cap left
  out. It writes tree objects but moves no ref and logs no op.

## WO-snapshot-2: size cap
- A file new against HEAD and over the cap (default 5 MB; caller sets) is left out of the snapshot and listed in
  the result as refused, with the cap. Files already in HEAD are never refused. A refused file is left out as one
  exact path (SPEC-gitio "Step 2").
- "New" means not in HEAD: a file not in HEAD that is renamed, or grows past the cap, is refused and drops out of the
  next snapshot, listed (S-31).
- folder_saved_state applies the same cap: it compares the capped tree, so a folder whose only change is a refused file reads
  saved, and the refusals are always reported in the outcome, never silently (S-31).

## WO-snapshot-3: save
- `save(folder, target, sentence, extra_folders, size_cap, rule) -> SaveOutcome` (and `save_from_snapshot(folder,
  target, sentence, built_on, snap, rule) -> SavedWithSnapshot`, `rule` the SaveRule below, for a caller that
  already took the snapshot under the same lock, `built_on` being the HEAD it read after that snapshot: the
  parent, the change ID's source, and BranchMoved when the branch is no longer there): snapshot_folder, then a
  commit on the folder's branch with that tree, parent HEAD, the sentence as subject, trailers Wuji-Change-Id (the
  request's; S-2), Wuji-Request, Wuji-Zone; branch moved by oplog apply; then the folder's index set to the new
  HEAD (gitio set_index, files untouched; S-33).
- The change ID lives on the request's own commits (S-34): save reads HEAD's trailers; when HEAD's Wuji-Request
  and Wuji-Zone are the target's, it reuses HEAD's Wuji-Change-Id; otherwise (HEAD is the zone's tip or another
  request's commit) it makes a new one. A HEAD of this request with no Wuji-Change-Id is an error, not a new ID.
- Nothing changed since HEAD: no commit and no branch move, says so (the snapshot ref still moves when the tree
  differs from the last snapshot, as snapshot does; S-41); the index is still set to HEAD's tree (set_index),
  which repairs an earlier save whose branch moved but whose index step failed (IndexNotSet) (S-41; WO-snapshot-3b).
- The sentence is the commit subject: one non-blank line; a blank or multi-line sentence is refused, not rewritten (S-41).
- No staging, no branch names asked for.
- **The save check** (ADR 0031): save and save_from_snapshot take a `SaveRule {allowed: [path], named: [path],
  refuse: [pattern]}` from the caller (cli builds it: the record's work-order and needed paths, `--path`, the
  config's `save_refuse`). After the snapshot and before any commit, each path whose entry differs between the
  snapshot's tree and the tree of the commit the save is built on is checked as SPEC-cli 02 says. That commit is
  HEAD as save reads it, and `built_on` for save_from_snapshot, which is not HEAD when the branch has moved. Any
  failing path is `SaveError::PathsRefused {paths: [{path, why}]}`: no commit, no branch move, no save op, the index
  as it was, the snapshot ref kept. The check runs before the branch is looked at, so when both apply PathsRefused
  is the answer, not BranchMoved. `allowed` empty means the caller has no record to check against (a zone folder),
  and only the pattern check runs.
- **What was saved:** a written save's outcome carries `saved: [{path, change: Added | Modified | Deleted}]`, the
  diff of the new commit's tree against the tree of the commit it was built on (its parent), in path order; empty
  when nothing was written.

## WO-snapshot-4: formatter
- `snapshot_folder_formatted(folder, target, extra_folders, size_cap, formatter)`: the entry point that runs a
  formatter command given by the caller (None: none, as snapshot_folder) on the changed files only (paths from
  status_paths), then takes the snapshot. A formatter failure does not stop the snapshot; it is listed.
- The caller must set a timeout: it is required, with no default and no "no limit". The formatter starts as the
  leader of its own process group; past the timeout the whole group is killed, so nothing it started outlives the
  limit or writes into the snapshot. It is listed as failed (timed out) and the snapshot goes ahead (S-35, S-37;
  WO-snapshot-4b, 4c). On Windows, which has no process group, the formatter starts in a job object of its own and
  past the timeout the whole job is ended, so there too nothing it started outlives the limit (SPEC-platforms On
  Windows 3, ADR 0029).
- All paths go in one argv, unbatched: too many paths fails the spawn, listed as a formatter failure naming the
  cause, and the snapshot goes ahead (S-35).
- Conflicted paths are never formatted: a formatter must not rewrite conflict markers; resolve (WO-join-3) owns
  them (S-35).

## WO-snapshot-5: commit named paths (G8's shared step; S-227, S-229; added 2026-11-23, Orc #4833)
- `commit_paths(folder, parent, paths, message) -> Result<CommitPathsOutcome::{Committed{commit, tree} | Same}, CommitPathsFailure::{Paths(CommitPathsError) | HookRefused(HookedCommitRefusal)}>`
  (the failure as "Commit hooks" below), `folder` the folder's top as for save. The shared step under
  `ccwuji commit-files`: land's commit_files_with_commit_hooks wraps it for the integration folder, cli for a zone
  folder (S-229). Objects only: snapshot moves no ref and writes no op; the caller holds the lock and its
  op moves the branch (S-25, S-16).
- The tree is `parent`'s tree with the named paths taken as the folder has them on disk: added, changed, or removed
  when gone. Every other path keeps the parent's content, whatever else is changed in the folder. The commit has
  the one parent and the caller's message, and is not snapshot's ref form (no snapshot ref moves).
- The named paths already as `parent` has them: Same, no commit. Same may still write loose blobs for the folder's
  other files (it builds the folder tree first); they are unreferenced and git's gc reaps them (Coord-snapshot's
  call, accepted).
- The folder's index takes the named paths' new entries (gitio set_index); other entries are unchanged in content.
  The caller's op moves the branch after the call returns: until it does, or if it fails, the named paths read
  staged against HEAD, and a repeat of the verb redoes both. A commit written with the index step failed is
  IndexNotSet, naming the commit; the caller moves no ref on any error.
- Refused before any git run, nothing written: an absolute path, a `..` part, a path through a symlink. Refused by
  git: a path ignored by git (NotAdded), a path list gitio's tree_with_paths_answered refuses. Its Unreadable (an
  answer from git that gitio cannot use), and a path that is not UTF-8, which it answers as a Git failure, are
  CommitPathsError::Git, with no commit, ref or index change (ADR 0014). Neither the size cap nor the
  build-output excludes apply: the caller names its paths (WO-snapshot-1 and 2 are folder snapshots, not this).

## Commit hooks (Wuji step 1; Orc #5457, snapshot #5454, squash xyxvvokw; follows #5426; the names as built, ADR 0010)
- save and save_from_snapshot are the save entry points. They make the save
  commit through gitio commit_with_hooks (SPEC-gitio "Commit hooks") on the saved tree and the built message, so the
  folder's pre-commit and commit-msg hooks run first, as under git commit; a save that writes no commit runs none.
  The commit message is the one commit-msg leaves. When the hook dropped or changed Wuji-Change-Id, Wuji-Request
  or Wuji-Zone, they are added again and the commit is made again with commit_tree; the hooked one is left
  unreachable. A refusing hook is SaveError::HookRefused, carrying gitio's HookedCommitRefusal: no save commit, no
  branch move, no save op, the index as it was; a snapshot step that wrote keeps its snapshot ref and op (the
  hookless safety copy ccwuji snapshot makes). Every other error is SaveError::Snapshot, carrying the SnapshotError.
  SavedWithSnapshot carries no snapshot_written: ccwuji join reports no snapshot move (Orc #5663).
- commit_paths is the named-paths step with the hooks. Same runs none; otherwise the commit is made through gitio
  commit_with_hooks and carries the message commit-msg leaves, and a refusing hook is CommitPathsFailure::HookRefused,
  carrying the HookedCommitRefusal, with no commit written and the index untouched. Other errors are
  CommitPathsFailure::Paths, carrying the CommitPathsError.
- snapshot_folder and snapshot_folder_formatted run no hooks; every save and named-paths commit goes through a hooked
  entry point (the hookless ones removed, snapshot wzvouupl).

## Reading the folder is git's (S-245, Orc #5155; decided, not a gap)
Every save, snapshot and commit_paths reads file contents through gitio snapshot_tree_excluding (ccvcslib q57), which
runs `git add --sparse -A`, and
git reads the worktree as it does for every git user. git lstats a file, then opens it by path. A process of the
same user writing inside the folder can swap an ancestor folder for a symlink between those two calls. git then hashes
a file from outside the folder under the inside path.
- **Not closed.** That writer can already copy the file into the folder itself, as the same user. SECURITY.md "Your
  machine is the boundary": Wuji adds no access control between processes of one user. S-224 made the same call
  for folders' clone race.
- **What snapshot does do.** It refuses a path through a symlink that is in place (commit_paths' ancestor check).
  git's own walk never follows a symlinked folder.
- **Not chosen:** a descriptor walk with a gitio hash-given-bytes step. Wuji would then read the worktree itself
  and re-implement `git add`. Its promise is plain git.

## Tests
ZUT: exclude list building, cap decision, parent choice and the no-change decision as data.
RIT (Nagatha; S-135): a sparse folder snapshots without touching its index; an unchanged folder writes nothing;
a new 6 MB file is refused and listed; save leaves `git status` clean.

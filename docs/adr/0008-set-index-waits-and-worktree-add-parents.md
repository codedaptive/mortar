# 0008: set_index waits on ccvcslib too; worktree_add makes the missing parent folders

- Date: 2026-11-29
- Decided by: Designer-Mortar, on Nagatha's integration run of gitio's conversions (Orc #6260).
- Spec changed: SPEC-gitio "Step 2": the bullet of operations that wait on a ccvcslib tag now lists four,
  `set_index` with them; a known difference for `worktree_add`; the "what gitio is now" sentence and the table's
  two rows say which operations wait.

## Why
- **set_index.** v0.4.0's q61 sets the index with `read-tree -m`, a one-tree merge. git refuses it when the folder
  has unstaged edits: `Entry '<path>' not uptodate. Cannot merge`. A folder move after a resolve sets the index under
  the resolved edits and keeps them (folders' `index_tree_moves.rs`), so on q61 that move would fail. gitio's
  `set_index` runs a plain `read-tree`, which never reads the files. ccvcslib was asked to answer q61 that way, on
  the same tag as q59, q62 and q63, and `set_index` keeps gitio's run until then.
- **worktree_add.** q64 asks that the new folder's parent exists, where `git worktree add` makes it, and folders
  makes request and attempt folders under parents that may not exist yet (`root_files.rs`). Making a folder is not a
  git run, so gitio makes the missing parents itself before asking q64. No ccvcslib change is needed, and callers
  keep git's behaviour.

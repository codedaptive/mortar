# 0023: the gitio and land spec after round 3 step B's removals

- Date: 2026-11-30
- Decided by: Designer-Mortar, for Wuji-2 round 3 step C (Orc #6787, from Coord-gitio #6785 on gitio wmrwslpv
  6ca8195b). Lands with land's step C, which removes `commit_files_with_hooks`.
- Spec changed:
  - SPEC-gitio Step 2, "When the old forms go": step B is done. Step E's reason for `Git::run`, `program` and `env`
    is corrected: nothing outside gitio uses them, and the step-1 hook runner pieces are their last users inside
    gitio, so they go with `commit_hooks` (ADR 0022 had said test fixtures used them).
  - SPEC-gitio Step 2, `tree_with_paths_answered`: its Returns are its own row in SPEC-gitio-3. It replaced
    `tree_with_paths` and `tree_with_paths_typed`, which went in step B.
  - SPEC-gitio Step 2, `snapshot_tree_excluding`: answers the tree's id with the folder's own index untouched (the
    Returns of the `snapshot_tree` row, which is gone from the WO-gitio-2 table). It replaced `snapshot_tree`.
  - SPEC-gitio "Step 2" commit hooks bullet and "Commit hooks": `commit_hooks`, `HookRefusal` and their runner
    pieces go in step E.
  - SPEC-gitio Tests: snapshot's ZITs prove a snapshot leaves the folder's index byte-equal; gitio's ZIT for it went
    with `snapshot_tree`.
  - SPEC-gitio-3: the `tree_with_paths` row is now `tree_with_paths_answered`'s, its Returns unchanged.
  - SPEC-land 03: the bullet naming the step-1 `commit_files_with_hooks` goes, with the form.

## Why
- **Names as built.** Step B removed `snapshot_tree`, `tree_with_paths` and `tree_with_paths_typed` (gitio
  wmrwslpv), and step C removes land's step-1 commit-files form. The spec names only what is on develop, plus the
  step at which each remaining old form goes.
- **The Returns stay where a form still follows them.** `tree_with_paths_answered` answers as the old
  `tree_with_paths` row says, so that row is renamed rather than deleted. The `snapshot_tree` row's git column
  described pathspec excludes, which Step 2 replaced, so its one Returns line moves into Step 2 and the row goes.
- **ADR 0022's reason for step E was wrong in one place.** gitio's verified list at its step B
  (workcrews/gitio/ledger/reports/WO-gitio-round3-b-return.md) finds no use of `Git::run`, `program` or `env`
  outside gitio. folders' tests only copy a `Git` with struct update, which does not name the fields. `Git::run`'s
  last callers are `set_hook_index.rs` and `git_hook_folder.rs`, both under `commit_hooks`.
- **The test that went is still covered.** snapshot's `tests/snapshot/sparse_excludes.rs` asserts the folder's index
  byte-equal after a snapshot (:31, :40, :69).

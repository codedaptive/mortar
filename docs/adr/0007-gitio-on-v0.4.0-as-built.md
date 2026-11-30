# 0007: gitio on ccvcslib v0.4.0 as built; three operations wait on a ccvcslib tag

- Date: 2026-11-29
- Decided by: Designer-Mortar, on gitio's return for WO-gitio-ccvcslib-v040 (squash owrmlykl), Kong's finding A
  and Orc's recommendations (Orc #6226).
- Spec changed: SPEC-gitio "Step 2" (a bullet for the three operations that keep gitio's runs; more known
  differences under "where ccvcslib's answer differs"; `snapshot_tree_excluding` in its bullet and table row) and
  "Commit hooks" (`HookedCommitOutcome`, `HookedCommitRefusal`); SPEC-land 01-squash and 03-land (the refusal's type).

## Why
- **The names as built.** gitio built its v0.4.0 forms beside the old ones, under new names, so callers could keep
  working while they move. Each caller moves once, onto these names. Going back to the spec's earlier names in
  the removal order would touch every caller a second time.
- **Three operations wait on ccvcslib.** v0.4.0's q59 and q63 refuse a path starting with `-`. Join and
  commit-files pass the folder's own paths and merge-tree's conflicted paths, so a repository holding a file
  named `-x` would stop them. ccvcslib already takes such paths in q46 and q57 for the same reason. v0.4.0's q62
  runs `read-tree -m -u` alone. In a partial folder, git only warns about an untracked file at a path the move
  adds, then writes over it. That would lose work that gitio's `folder_move` refuses today. ccvcslib was asked to
  answer the three as Wuji does. Until a tag has them, gitio keeps its own runs for these three, so Wuji step 2 is
  not done until that tag is pinned.
- **The other refusals are accepted.** A path that is not UTF-8 can exist only in a Linux repository, since macOS
  (APFS) and Windows file names are Unicode. ccvcslib takes such paths as text, as it did for q2. A refused one is
  a Git failure with no ref moved. q64's and q66's refusal of a leading `-` touches only names Mortar or the team
  chose. q52's refusal of a delete that expects the ref absent is a move that changes nothing.
- **Replay.** `can_replay` is true on every git at or above the 2.46.0 floor, so join's fallback never runs where
  cli lets a verb run. The mission names a replay fallback, so whether it stays is Bob's question, not settled here.

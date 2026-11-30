# 0010: snapshot's and land's forms as built; snapshot takes no git; the drive's one kill shim

- Date: 2026-11-30
- Decided by: Designer-Mortar, on snapshot's and land's returns for Wuji step 2, round 1 (Orc #6362; snapshot #6361;
  land, Orc #6359).
- Spec changed: SPEC-snapshot WO-snapshot-1 to 5, "Commit hooks" and "Reading the folder is git's" (the forms
  `snapshot_folder`, `snapshot_folder_formatted`, `folder_saved_state`, `save`, `save_from_snapshot`, `commit_paths`,
  with `SaveError` and `CommitPathsFailure`; no `git` parameter; trees through `snapshot_tree_excluding`); SPEC-land
  01-squash (`squash_with_commit_hooks`, `HookedCommitSquashError`) and 03-land (commit_files_with_hooks commits
  through `commit_paths`); SPEC-folders, SPEC-join and SPEC-cli 02 and 05 (the names they call); ACCEPT 00-index and
  03-kill (the drive's one kill shim).

## Why
- **The names as built.** As gitio did (ADR 0007), snapshot and land built their forms beside the old ones under new
  names, so callers keep working while they move. cli moves once, onto these names, and the removal round only
  deletes. Going back to the old names would touch every caller twice. The old forms go with gitio's runner: snapshot's
  `snapshot`, `snapshot_formatted`, `saved_state`, `save_with_hooks`, `save_from_snapshot_with_hooks` and
  `commit_paths_with_hooks` with `SaveHooksError` and `CommitPathsHooksError`, and land's `squash_with_hooks` with
  `HookedSquashError`. Until then they keep their own bodies, which the spec no longer describes.
- **Snapshot takes no `git`.** Every snapshot form already ran git in the folder it was given and never read the
  caller's `Git`. The parameter told the caller nothing. The folder must still be its top.
- **Trees through `snapshot_tree_excluding`.** SPEC-gitio retires gitio's `snapshot_tree`, so every tree snapshot
  builds from the folder goes through `snapshot_tree_excluding` (ccvcslib q57), which still runs `git add -A`. The
  excludes were always folder names in this spec; only the call that takes them changes.
- **The drive's one kill shim.** The acceptance drive kills only at a ref update, with `write_git_path_kill_shim`
  (`crates/cli/tests/accept/world/world_killed.rs:29`). ACCEPT also named the verb shim, which only cli's own tests
  use, as they now use the first-call shim. ACCEPT names what the drive runs.

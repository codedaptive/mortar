# SPEC join (Designer-Mortar, 2026-11-13)

Governed by: feature list §1 (`join`, `resolve`), §2 (replay, conflicts as a list, early overlap, remembered
resolutions, merge rules by path); mission Fixed inputs (replay fallback) and Done 1, 3; 6-TO-FORGE §2 (merge-tree,
replay, `--attr-source`). Depends on gitio, oplog (and folders' move, snapshot's folder_saved_state via the caller). Join
stops after a rebase: S-20. Conflict state: S-21.

## WO-join-1: replay in the store
- `replay(base, tip, onto)` (S-28): gitio replay with `--attr-source=<onto>` when replay_available, else per commit of gitio rev_list(base, tip): merge_tree with
  `--merge-base=<parent>`, `--attr-source=<onto>`, onto the running tip; commit_tree with the original message,
  author and trailers (change ID kept). Both paths read merge attributes from onto (S-39).
  The fallback refuses a commit whose author date is empty, naming it, before commit_tree: the date could not be
  handed back unchanged and the commit would be re-dated silently (S-43; WO-join-1c). Clean: the new tip. Conflicted: the commit, the conflicted tree and its
  files. Moves no ref. Messages and trailers are copied as they are; repairing a bad trailer is not replay's job (S-28).
- Empty commits, one rule for native replay, the fallback and resolve's continued replay (S-121 (1), WO-join-8): a
  commit that becomes empty (its merged tree equals the running tip's, its own tree differs from its parent's) is
  dropped; a commit already empty at its source is kept; a range wholly dropped is Clean(onto).
- Native replay is used only where it keeps that rule (ADR 0015). git 2.46.0's replay keeps a commit the replay made
  empty; git 2.56's drops it. So after a clean native replay, join counts the empty commits (tree equal to its
  first parent's, as the fallback's `--merge-base=<parent>` reads it) in what replay made and in the source range. More in the result means replay kept one it made empty:
  join leaves that result unused (replay moves no ref, so its commits are unreachable) and replays the range with
  the fallback. A join then gives the same history on every git at or above the floor.
- `replay_mapped(git, base, tip, onto) -> MappedReplay { result: ReplayResult, mapped: Vec<MappedCommit { source,
  replayed }> }` (S-121 (1), WO-join-8): always commit by commit (native replay prints only the tip and cannot map
  a drop; no guessed mapping, S-120). Oldest first; each commit maps to the running tip after it; a dropped commit
  to the previous tip, or onto. Clean: the last entry's replayed is the tip; an empty range: Clean(onto), no
  entries. Conflicted: only the commits before the conflicted one are mapped. Checks onto first; a missing tip is
  TipMissing. Writes objects, moves no ref. replay and replay_mapped give the same trees, messages, authors and
  chain; identical commit ids are not promised.
- Before any replay or merge_tree, join checks the `--attr-source` commit exists (gitio rev_parse): git exits 0 with
  every attribute unspecified when it names no object, and a `merge=union` file would then conflict.

## WO-join-2: join
- The caller holds lock `join-<zone>` and has run oplog recover (S-16). Request base == zone tip: one op moves `zone/<zone>` to the
  request tip (fast-forward only). Zone moved: replay the request onto the zone tip; clean: one op moves the request
  branch; join returns the old and new tips and the caller runs folders move_folder (join does not depend on
  folders; S-47); stop, saying the unit tests must run again and the next step is `ccwuji join`
  (S-20). Conflicted: no ref moves; the conflict state written (S-21); the files listed; next step `ccwuji resolve`.
- Repeat-safe: a request already contained in the zone answers "joined" and moves nothing.

## WO-join-3: resolve
- First run: write the conflicted tree's versions of the conflicted paths into the folder (gitio write_blob_paths,
  markers included). A conflicted path the conflicted tree lacks (rename/rename) is skipped and listed (S-50); so is
  a conflicted submodule (gitlink) path, listed with its next step: populate the submodule in the folder and check
  out the commit it should have there, then resolve again (an empty submodule folder is recorded as the request
  tip's commit). The next run takes it from the caller's tree like any other path (S-64).
- The paused state (S-21) also holds `files_written` and `rebased_to`, so resolve tells a first run from a next and
  a repeat finishes once (S-62).
- Next run: refuse while any marker remains in those files; else take the folder's tree from the caller (cli runs
  snapshot and passes it; join does not depend on snapshot; S-46). The resolved tree is gitio
  tree_with_paths_answered(conflicted tree, caller's tree, conflicted paths): only the conflicted paths come from the
  folder, and a path absent there is deleted (S-50). A conflicted path that became a folder is
  tree_with_paths_answered's refusal: resolve refuses, naming the path, and commits nothing. Its Unreadable (an
  answer from git that gitio cannot use) is refused too: resolve refuses naming no path, with gitio's message as the
  reason, and commits nothing (ADR 0014). Use the resolved tree as the resolved commit and continue the replay from
  S-21's state.
- While paused the folder stays at the request tip; the caller moves it only after the join completes (S-20, S-47).
  Edits outside the conflicted files are not part of the resolution.
- When a resolve completes the replay (S-87): before its final op, folder_tree = gitio tree_with_paths_answered(old request
  tip's tree, caller's tree, every path resolved in this join, all rounds; the paused state keeps them). Rebased
  carries `folder_tree: Option<Oid>` (None from a plain join) and the final op records it in its `values` under the name
  `folder_tree` (SPEC-oplog WO-oplog-1, S-89; WO-join-3e, after WO-oplog-12), for the
  caller's folder move and for its repeat after a kill.

## WO-join-4: early overlap
- `overlap(git, &[OpenRequest{name, base, tip}]) -> Vec<OverlapPair>`: the caller (cli) lists the zone's open
  requests from the folder records and passes each one's tip, or its last snapshot when it has one. For each,
  changed_files(base, tip); every pair sharing a path, with the paths. Read only (S-45).

## WO-join-5: remembered resolutions and merge rules by path
- On resolve, record per path: key = (base, ours, theirs blob ids), value = resolved blob, in
  `<common>/wuji/resolutions/`. In replay, a conflicted path whose key is known gets its remembered blob.
- `merge=union` honoured through `--attr-source`. Paths whose attribute is `merge=wuji-regenerate` (or
  `merge=mortar-regenerate`, its spelling before the rename; ADR 0027) (lock files) are taken from the onto side and
  listed as needing regeneration; Wuji runs no build.

## WO-join-6: a request on its partners' merge (M9 G6; S-228, S-231, S-233; added 2026-11-23, Coord-join #4866)
- `make_partner_merge(git, zone_tip, partners) -> Merged(RequestBase{base, partners}) | Conflicted{zone, files}`:
  the zone tip merged with each partner tip in turn (merge_tree with `--attr-source`, rules by path as in replay),
  then commit_tree with parents the zone tip and the partners as given. Partners already in the zone are dropped;
  with none left the base is the zone tip. Deterministic: the zone tip's author is M's author and committer, with
  its date, so a repeat makes the same M (S-233 (1)). Used by the cut (`ccwuji folder request --with`) and by
  join_on_base's moved case. A conflict names the partner zone and files and makes nothing.
- `join_on_base(git, folder, zone, request_ref, &RequestBase, actor) -> Plain(JoinAnswer) | ZoneJoined{..} |
  Rebased{.., base} | PartnersConflicted{zone, files}`. No partners: today's join, as Plain. Zone and partners where
  M had them: M..tip replayed onto the zone tip, one op moving the zone and the request ref, no stop (S-231). Moved:
  M' made as above, M..tip replayed onto it, the request ref moved, the new base returned for the caller's record,
  stop (S-20). A conflict making M' is PartnersConflicted: a refusal, nothing moved, no paused state. A missing
  partner ref is JoinRunError::ZoneMissing.
- A replay conflict pauses as WO-join-3. The paused state (wuji-join.json) gains optional `base` and `partners`
  keys, absent for a plain join, so resolve hands the caller the request's new base. `resolve_on_base` returns it
  with Rebased. In the unchanged case the base after the resolve is {zone tip, no partners}: the request's commits now
  sit on the zone tip without the partners' content, and the folder moves there with them (S-87, S-88), so it holds
  no partner files (S-233 (2)).

## WO-join-7: ops record the request base (M9 G10; S-239, S-242 (6); added 2026-11-23, Orc #5067)
The cli rewrites the folder record's `base` (the join boundary, S-239) after a join or resolve that replays the
request, and must finish or undo that rewrite after a kill (SPEC-cli 03). So join records the base in its ops.
- **What records it.** join_on_base's join-rebase op and its join-zone-request op record the request base before and
  after, in the op's values (SPEC-oplog `values`). So does resolve's final op, for a pause that came from
  join_on_base.
  - The keys are `base_before`, then `base_after`, after the op's existing values.
  - Each value is `{"base":<hex>,"partners":[{"zone":<name>,"tip":<hex>}...]}`.
  - Before is the RequestBase passed to join_on_base. After is:
    - for a plain Rebased or a ZoneJoined: the zone tip replayed onto, with no partners;
    - after a remerge: the new merge and its partners;
    - for resolve's final op: the paused state's base, or `{onto, []}` when the state kept none.
  - Resolve's final op values are `[folder_tree, join_state, base_before, base_after]`.
  - Nothing records base values in three cases, and all three keep their log byte-identical:
    - a fast-forward, which leaves `base` unchanged (S-239);
    - plain `join::join`, which knows no base;
    - a state paused before this change.
- **`recorded_base(op) -> Recorded{before, after} | NotRecorded | Unreadable{reason}`** is the one public reader. It
  takes the op only: the caller picks the record (for example the newest done join op on the request ref).
  - NotRecorded: another kind, or an op lacking either value (ops older than this). NotRecorded is never an error.
  - Unreadable: a value that does not decode. Its reason starts with the key.
  - Any phase is read. An undo leaves the undone op's values in the log, so `before` stays readable.
- **`resolve_on_base` answers the base after beside every Rebased:** the state's base, or `{onto tip, []}` for a
  plain pause. Before this change a plain Rebased answered None. Every other answer is still None.
- **`wuji-join.json` may carry `base_before` and `partners_before`,** after `base`/`partners`. They are written
  only when set, so older states read unchanged.
- **The join-zone-request op keeps the zone ref Protected** (Orc #5067), and goes through oplog's
  `apply_protected_with_values` (SPEC-oplog WO-oplog-1; WO-join-zone-move-protected). Orc's ruling (#5148) covers a
  zone moved after join read it:
  - Sideways, or forward past the tip read: Protected. Nothing is written to the log and nothing moves.
  - Back to an ancestor of the tip read (an outside rewind): oplog's forward check passes it, and the transaction
    fails on the stale old value. The answer is OpFailed, with intent and failed records written and nothing moved,
    as before. oplog's check is unchanged.
  - When the op has no zone move (`to` is the zone tip), there is nothing to protect.

## Tests
ZUT: commit selection, overlap computation, resolution keying, the S-20/S-21 decisions as data.
RIT (Nagatha; S-135): fast-forward join; a zone moved under a request rebases and stops; a conflict lists files,
writes markers, resolves and joins; `merge=union` merges clean; a kill mid-join recovers and a repeat finishes once.

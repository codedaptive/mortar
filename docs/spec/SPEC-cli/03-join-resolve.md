# WO-cli-3: join, resolve

## ccwuji join
1. Unsaved work is never a refusal (feature list §1, "no dirty-tree refusals"): the cli first runs save with the
   subject `<request>: work saved at join` when the folder is not saved (S-72). Files the cap refused are listed.
2. join::join under `join-<zone>`:
   - Joined (fast-forward of the zone): `next: wait for the zone's tests`. A repeat answers the same.
   - Rebased (the zone had moved): the cli moves the folder (folders move_folder with join's old and new tips,
     S-47, S-49), prints that the unit tests must run again, `next: ccwuji join`.
   - Conflicted: exit 1, the files, then the line "ccwuji resolve writes both sides into these files with markers; fix
     them, then run ccwuji resolve again", then `next: ccwuji resolve` (S-178). The folder is left at the request tip
     (S-50).
   - A set member (a record with partners, M9 G6; S-228, S-231, S-233): join_on_base on the record's base.
     ZoneJoined (zone and partners unmoved): the zone takes only the request's own commits, and the record is
     rewritten to {the zone's tip before the join, no partners} (S-242 (1)) before the folder moves from the old
     request tip to the new one. When the request had no own commits and the zone did not move, the answer says
     so; it does not say "moved from X to X". Rebased (a partner or the zone moved): the request is replayed onto a
     new merge M', and the record is rewritten to M' and its partners before the folder moves. Next is "run the
     unit tests, then ccwuji join". When no partners are left, the request was replayed onto the zone and the answer
     says that. PartnersConflicted: exit 3, naming the partner and the files, nothing moved. A request with no
     partners: join_on_base is join, every answer as above.
   - The folder record's `base` is the join boundary (M9 G10, S-239; Bob 2026-11-23 #5021), the zone commit the
     request's own commits sit on. Joined (a fast-forward) leaves it. Every answer that replays the request onto a
     zone tip rewrites it before the folder moves, with folders rewrite_request_base under `join-<zone>`. A plain
     Rebased rewrites it to {the zone tip replayed onto, no partners}, and so does a plain Rebased from `ccwuji
     resolve`. G6's partner answers already do this: ZoneJoined to the zone's tip before the join, a partner Rebased
     to the new merge. A failed rewrite is reported as G6's rewrite_then_move reports it, and the folder does not
     move. Join's part (S-242 (6)): a plain pause gives resolve no base today, so resolve_on_base returns the tip the
     replay is onto for a plain join too. Join's rebase op and resolve's final op record the base before and after
     (apply_with_values), and join has one public reader for them, so cli can finish or undo a rewrite exactly. That
     reader also closes G6's open kill window for a partner Rebased and its undo (WO-cli-g6 return, Found work 1).
     Order: join, then cli.
3. A kill between join's branch move and the folder move: the next join or resolve sees the branch ahead of the folder
   and finishes the move first. status only reports it, with `next: ccwuji join` (S-85). A pending move left by a
   plain rebase, whether join's or resolve's, finishes the record's `base` rewrite first, as G6's finish_pending_move
   already does for a joined partner request. The new base is the one the rebase op recorded, read through join's
   reader (G10, S-239, S-242 (6)). An undo of such a rebase puts the recorded old base back.

## ccwuji resolve
- First run in a paused join: join resolve writes the conflicted files with markers into the folder; paths it
  skipped (S-50) are listed; exit 1, `next: fix the files, then ccwuji resolve`.
- Next run: markers remain: exit 1 naming each file with its marker lines, `next: fix the files, then ccwuji resolve`.
  Otherwise the cli takes a snapshot, passes its tree to join
  resolve (S-46), and reports as join does (Rebased, or Conflicted again on a later commit).
- Rebased from a resolve carries `folder_tree` (S-87): the cli calls folders move_folder(old, new, saved = true
  from the snapshot just taken, index_tree = folder_tree). After a kill, item 3's detector reads folder_tree from
  the join op's `values` (S-89) and passes it the same way.
- The move refused over an edit outside the resolved files (a path the zone changed): exit 3, the paths and the
  snapshot ref that holds them, `next: put those files back to the folder's version, then ccwuji join`.
- A set member's resolve (S-233 (2)): when the resolve leaves the set's merge (the request now sits on the zone
  tip without the partners' content), the answer says so (JSON `left_partners`), the record is rewritten to {zone
  tip, no partners}, and next is `ccwuji join`.
- join resolve's refusals are exit 3, owned by this request; the first line names what the steps before resolve
  moved, if anything, then join's reason:
  - the request ref moved since the pause: `next: put <ref> back at <id>, then ccwuji resolve`;
  - a conflicted path that is a folder, or one join refused naming it: `next: put a file at that path, then ccwuji
    resolve`;
  - a refusal naming no path (SPEC-join WO-join-3: an answer from git that join cannot use): `next: fix what the
    reason says, then ccwuji resolve`;
  - a state file join did not write, which is kept: `next: mend or remove that file by hand, then ccwuji join`.
- No paused join: exit 0, says there is nothing to resolve, `next: ccwuji join`.

## Tests
ZUT: the step sequence for each join outcome as data. RIT (Nagatha, cli_rit; S-136): the Done-4 path: a request joined, a zone
moved under a request, a conflict listed, resolved and joined, using only these verbs.

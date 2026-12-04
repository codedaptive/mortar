# WO-cli-4: undo

## ccwuji undo   (the agent's own last step, in its own folder only)
- Scope (S-73): the last done op whose actor is this folder's `<zone>/<request>` and whose refs are all this
  request's own (`req/<zone>/<request>...`, `refs/wuji/snap/<zone>/<request>`). An op that moved the zone
  branch (a completed join) is not in scope: exit 3, saying the zone owns it and what to ask for.
- Before anything, a snapshot is taken, so the state being left can be restored (`ccwuji restore`, WO-cli-5).
- oplog undo for that op; then the folder:
  - undo of a save: files untouched, index set to the restored HEAD (gitio set_index); the work shows as unsaved.
  - undo of a rebase: folders move_folder back to the old tip, and the folder record's base is put back to the
    base it had before the rebase (G10 item 6). Undo chooses its target first (a log read only);
    a refused target changes nothing (S-142 (1)). Then it finishes any pending folder move, as join does
    (refused: exit 3, nothing undone), then acts. The target is the same in either order (S-143 note). A refusal or kill after the undo op
    leaves a pending move the detector knows (the undo names the join-rebase it reversed): status reports it
    with next `ccwuji undo`; undo, join, resolve and save finish it first (S-143).
  - undo of a resolve step: the paused join's state restored with the refs.
    A restore refused after the undo op is written: exit 3, lines `op <X> was undone by op <Y>; the paused join
    was not put back` and the refusal's why, next `ccwuji undo`; the repeat answers already undone and runs the
    restore again, so it finishes once the cause is gone (S-155).
    Refused before any snapshot or op (exit 3, `nothing was changed`; S-162): a resolve recorded without the
    paused join's state (older format): `op <X> resolved a join before Wuji recorded the paused join, so undo
    cannot put it back`, next `change the files, ccwuji save, then ccwuji join`. A paused-join file Wuji cannot read:
    `<path> is not a paused-join file Wuji wrote: <why>`, `the file is kept`, next `mend or remove that file by
    hand, then ccwuji undo`; the file is never overwritten or removed.
- A ref moved since by someone else: exit 3, naming the op and actor (SPEC-oplog WO-oplog-2).
- An evidence record in the way (SPEC-oplog WO-oplog-2, ADR 0043): exit 3, `<ref> is an evidence record, which is
  never moved`; undo's next `leave <ref> as it is; ask the zone's coordinator if the op must still be undone`;
  restore's next `restore without <ref>: an evidence record is never moved`.
- Nothing to undo: exit 0, says so. `next:` as status would give.

## Tests
ZUT: the scope filter over a history; which folder step follows which op kind.
RIT (Nagatha, cli_rit; S-136): save then undo keeps the files; undo after a rebase; undo of a joined request is refused.

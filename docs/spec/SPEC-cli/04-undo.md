# WO-cli-4: undo

## mr undo   (the agent's own last step, in its own folder only)
- Scope (S-73): the last done op whose actor is this folder's `<zone>/<request>` and whose refs are all this
  request's own (`req/<zone>/<request>...`, `refs/mortar/snap/<zone>/<request>`). An op that moved the zone
  branch (a completed join) is not in scope: exit 1, saying the zone owns it and what to ask for.
- Before anything, a snapshot is taken, so the state being left can be restored (`mr restore`, WO-cli-5).
- oplog undo for that op; then the folder:
  - undo of a save: files untouched, index set to the restored HEAD (gitio set_index); the work shows as unsaved.
  - undo of a rebase: folders move_folder back to the old tip, and the folder record's base is put back to the
    base it had before the rebase (G10 item 6). Undo chooses its target first (a log read only);
    a refused target changes nothing (S-142 (1)). Then it finishes any pending folder move, as join does
    (refused: exit 1, nothing undone), then acts. The target is the same in either order (S-143 note). A refusal or kill after the undo op
    leaves a pending move the detector knows (the undo names the join-rebase it reversed): status reports it
    with next `mr undo`; undo, join, resolve and save finish it first (S-143).
  - undo of a resolve step: the paused join's state restored with the refs.
    A restore refused after the undo op is written: exit 1, lines `op <X> was undone by op <Y>; the paused join
    was not put back` and the refusal's why, next `mr undo`; the repeat answers already undone and runs the
    restore again, so it finishes once the cause is gone (S-155, after S-143's exit 1).
    Refused before any snapshot or op (exit 1, `nothing was changed`; S-162): a resolve recorded without the
    paused join's state (older format): `op <X> resolved a join before mortar recorded the paused join, so undo
    cannot put it back`, next `change the files, mr save, then mr join`. A paused-join file Mortar cannot read:
    `<path> is not a paused-join file mortar wrote: <why>`, `the file is kept`, next `mend or remove that file by
    hand, then mr undo`; the file is never overwritten or removed.
- A ref moved since by someone else: exit 1, naming the op and actor (SPEC-oplog WO-oplog-2).
- Nothing to undo: exit 0, says so. `next:` as status would give.

## Tests
ZUT: the scope filter over a history; which folder step follows which op kind.
RIT (Nagatha, cli_rit; S-136): save then undo keeps the files; undo after a rebase; undo of a joined request is refused.

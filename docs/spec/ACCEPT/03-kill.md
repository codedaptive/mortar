# ACCEPT-3: nothing lost, nothing twice (mission Done 3)

"Mortar is killed in the middle of a join and of a landing; after a restart the repository is consistent, the
operation log says what happened, and repeating the command finishes it once."

## How it kills
`mr` runs with testkit's PATH kill shim first on its PATH (`write_git_path_kill_shim`, put first with
`path_with_first`): at the nth ref update it is armed for, the shim SIGKILLs its parent, the Mortar process, before
or after running that update (`KillPoint`), and holds a gate until the drive (`run_with_kill_gate`) has reaped it.
A kill at another git call uses `write_git_path_verb_kill_shim`, which counts the calls of one git verb. The drive arranges that the armed transaction is the step's own (saved first, so join's branch move
is the first update-ref; the land squash already made) and proves it from the op log: the open intent's kind is the
step's (join, land, publish).

## Cases (each: kill, then "after a restart" = the same command again, no shim)
1. Join, killed before its ref transaction: the zone branch unmoved; the next `mr join` finishes; `mr log`
   shows the killed op closed failed (not-moved) by recover and one done join; the zone moved once.
2. A rebase join (the zone has moved since the request's fork, so join rebases the request branch), killed after
   its ref transaction, before the folder move: the request branch moved (S-150: a join that moves the zone branch
   has no folder move); `mr status` reports
   the stalled move with `next: mr join`; `mr join` finishes the folder move; the log shows the op done
   (closed by recover) and no second branch move.
3. Land, killed before and after its integration move: `mr land <same commit>` again: integration holds the
   squash once (one landing commit); the log says what happened.
4. Publish, killed between its push and its local move: `mr status`/landing state says a publish was
   interrupted; `mr publish` again: Published; the remote and local origin at the landed commit once; the
   push intent closed done by publish (S-103), not by recover.

## Consistent (checked after every case)
`git fsck` clean; no lock left held; every request and attempt folder's HEAD and index match its branch (no
half-merged folder; a zone folder moves only after publish, S-115 (1), S-140, S-150); no
open intent left in the op log except the case's own while it is being repeated; repeating the finished command
once more moves nothing (exit 0, already done).

# WO-land-4: publish

## publish(git, refs, actor) -> Published {origin} | OriginMoved {found} | NothingToPublish
- From the landing state: expected = origin_at_start, new = integration.
- **Evidence** (10-evidence.md, ADR 0031): before step 1, `new` missing a name of the rule's `publish` list, or a
  member squash missing a `land` name, is answered `EvidenceMissing {commit, names}`: nothing pushed, nothing
  moved. Step 1's push carries the evidence refs of `new` and of each member squash with the branch, in one atomic
  push. A repeat that finds the push landed finishes step 2 without checking again.
- Step 1, the remote: one atomic gitio push_labelled to remote: first new -> `refs/heads/<origin_branch>`, lease =
  expected; then each evidence ref of `new` and of each member squash, at its record, lease = absent. The push
  intent's op lists each evidence ref as a creation (old null), so the guard's pre-push allows it (06).
  Refused because the remote is not at expected: OriginMoved. Then fetch the remote branch, one apply_protected op
  fast-forwards the local origin branch to it, back_out, and the answer says to land again (v5.5 §8 step 4). A
  fetched commit lacking a `publish` name of the rule is not taken in: `OriginUnevidenced {found, names}`, with no
  fast-forward and no back_out (10-evidence.md "Where it is checked", ADR 0038).
- Step 2, the local origin branch: one apply_protected op, expected -> new (a fast-forward by construction; S-29
  refuses anything else). Then the clean-up (finish_publish). For each member of the batch in landing order (M9 G9,
  S-241), when `refs/wuji/squash/<zone>` still holds that member's squash, one `publish-squash` op with its
  change ID deletes it. A ref already gone, or holding another commit (the zone squashed again during the landing),
  is left alone. Then the landing state is removed. A repeat after a kill finishes once. One push and one origin
  move serve the whole batch. The push and origin ops carry the newest member's change ID.
- The push runs inside a remote intent opened through oplog's remote-intent entry point (S-103, WO-oplog-13);
  publish closes it with
  close_intent from the push's answer. recover leaves it open.
- Kill between step 1 and 2: the repeat finds its open push intent by its key, reads the remote, closes the intent
  (Done when the remote contains `new`, Failed at `expected`), then skips the push when the remote contains `new`
  and finishes step 2 (S-110).
  Status and the landing state report an open push intent: "a publish was interrupted; next: ccwuji publish".
- After a push error, publish re-reads the remote; not at `expected` is OriginMoved (the guard's pre-push may refuse
  before git's lease does) (S-103), unless the remote contains `new` (next line).
- A remote at or past `new` (`new` is the remote's tip or its ancestor): the push landed. Published {origin: new}, the
  local origin fast-forwards to `new` and the clean-up runs; the remote's later commits are not publish's to take
  in. Only a remote that does not contain `new` is OriginMoved (S-110).
- Local origin already at `new`: step 2 ran. With this publish's push intent closed Done, the remote was at `new`;
  finish the clean-up and answer Published (pushed) without reading the remote (S-103). With no push intent, the run
  that moved it was a push-off run: finish its clean-up without a push and answer Published (not pushed); a repeat
  finishes the run that was started (S-220).
- Origin is never moved backward by any path here.

## publish with push off (M9 G4, S-217)
- The caller passes push = false (cli `ccwuji publish --no-push`): for a repository whose published branch is itself
  the gated one, where a check comes between the publish and the push, which then comes from the checker's own clone
  (Bob #4728, S-222). A team whose base is develop uses the plain publish.
- Step 1 does not run: no push, no remote intent, the remote is not read.
- A push intent of this publish still open (a push-on run killed between its steps): refused, nothing changed; next
  `ccwuji publish`, which reads the remote and closes it (S-220).
- Step 2 as above: one apply_protected op, local origin expected -> new, then the clean-up op.
- Local origin already at `new`: the clean-up, Published (the repeat after a kill between step 2 and the clean-up).
- Local origin anywhere else: OriginMoved {found: the local value}, back_out, land again; nothing is fetched.
- The answer says whether it pushed (cli JSON `pushed`): true only when this publish's push intent closed Done,
  false otherwise, on either verb (S-220).

## Tests
ZUT: the step decision from (remote value, local value, state).
ZIT (G9): a batch of two publishes with one push and deletes both squash refs; a member's ref moved by a re-squash
during the landing is left; a kill between two publish-squash ops, then a repeat, deletes the rest once.
RIT (Nagatha; S-135): publish moves remote and local; a remote moved by someone else gives OriginMoved, integration back
on the fetched origin, nothing lost; a kill between the steps, then a repeat finishing once.

# WO-land-3: land and back out

## land_batch(git, refs, squash, actor) -> BatchLandAnswer::{Landed {integration} | Conflicted {files} | Busy {change_id} | ZoneInBatch {zone, change_id}}
- **A landing is a batch** (M9 G9, S-241; Bob 2026-11-23 #5021; v5.5 §8, rule 13): one or more squashes merged
  onto integration in turn, then one test run and one publish. The landing state holds the batch in landing order
  (below). The batch's tip is its newest member's `integration`, resolved as below, so a commit_files_with_commit_hooks commit on
  it counts.
- **land_batch is the only landing entry** (land uynvrklr, Orc #5626): a single landing is a batch of one. `mr land`
  calls it and `mr back-out` calls back_out_batch (SPEC-cli 06).
- land_batch decides in this order:
  - **Repeat:** the squash is a member and integration is at the batch tip. Answers Landed with that member's
    `integration` and moves nothing.
  - **Resume:** the newest member is this squash, and integration is where it stood before that member: origin
    (with `origin_at_start` == origin) for a first member, else the member before it's `integration`. This is a
    land killed between writing the state and its op, and it lands the state's commit.
  - **Append:** integration is at the batch tip, the tip is not origin, and the squash is not a member. A
    published batch whose state is not yet removed has its tip at origin, so it takes no append: that is Fresh. A
    member already holds this
    squash's zone: ZoneInBatch, naming it, with nothing written (a zone has one squash out; a re-squash lands in
    the next batch). Otherwise the target is the merge, as below, onto the batch tip, and the state is written with
    the squash appended.
  - **Fresh:** integration is at origin and none of the above holds. A new batch of one, as before G9. A state left
    by a landing that never moved integration, or by a publish killed before its clean-up, does not block, because
    the caller holds lock `land`.
  - **Otherwise** integration is off origin and not at the batch tip: Busy, naming the newest member's change ID;
    with no state, NoLandingState as today. Nothing is written.
- With one squash per batch, every answer and every ref move is as before G9.
- squash's parent == integration: fast-forward. Otherwise a merge commit with parents [integration, squash], tree
  from merge_tree(integration, squash), message `land <change id> (<zone>)` (S-58). The reviewed commit is never
  rewritten, so an approval naming its id still names what landed.
- Conflicted: integration not moved (it stays where it was before this squash), no state written, files listed,
  next step: back to the zone. The batch goes on: the next land appends to the same tip (v5.5 §8 step 1).
- One op moves integration (expected old = the tip it was decided on: origin, or the batch tip), with the squash's
  change ID. The landing state `<common>/mortar/landing.json` {origin_at_start, landings: [{change_id, zone,
  squash, integration}...], pending?} is written before the op and read by back_out, publish,
  commit_files_with_commit_hooks, status and recovery (S-59). A state in the one-landing form ({change_id, zone, squash, origin_at_start,
  integration, pending?}, as written before G9) is read as a batch of one, so a landing in flight across the
  upgrade finishes. A batch of one is still written in the one-landing form (Orc #5114), so older readers and pins
  see no change. The batch form is written from the second member on. Its readers that name one landing (status's fields, the ops of back_out and publish) take the
  newest member. `pending` is optional and written only while commit_files_with_commit_hooks has one in
  flight (below); each reader resolves it against integration's tip first (resolve_landing_state): at the tip, it is
  the newest member's integration; elsewhere it is dropped. The caller puts the integration folder on the new commit
  (folders move_folder).
- `read_landing_batch(git) -> Result<Option<Vec<BatchMember {change_id, zone}>>, LandingStateError>` (S-243): the
  batch's members in landing order, from the resolved state, or None with no state. It reads and writes nothing
  else. cli reads it after land_batch answers Landed (which member this is), and before publish (the zones that
  after-publish is named for, since publish removes the state). It answers LandingStateError::Git (the repository's
  path and the git error) when the common dir cannot be found; reading the state answers Read or Corrupt.

## commit_files_with_commit_hooks(git, refs, paths, message, actor) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> (M9 G8; S-227, S-229, S-234; hooks Wuji step 1, Orc #5538; the hookless commit_files removed, uynvrklr; on q74 since Wuji-2 round 3, ADR 0020)
- `HookedCommitFilesCommitError::{CommitFiles(CommitFilesError) | Refused(gitio::HookedCommitRefusal)}`.
- The step-1 form, `commit_files_with_hooks` (HookedCommitFilesError, refusing with gitio's step-1 HookRefusal), has
  no caller outside land once cli's `mr commit-files` moves to this one (Wuji-2 round 3 step B). land removes it in
  step C, before SPEC-gitio's step-1 `commit_hooks` goes (ADR 0022).
- `git` is rooted at the integration folder; the caller holds lock `land` and has run recover. Refused, nothing
  written: no landing state (NotLanding); the state, resolved, names another commit than integration's tip (NotLanded);
  the folder's HEAD is not at the tip (FolderOffTip).
- snapshot commit_paths (SPEC-snapshot WO-snapshot-5) writes one commit of the tip's tree with `paths` as the folder
  has them, one parent (the tip), the caller's message, no Mortar trailers; its Paths refusals pass through as Paths,
  its HookRefused as Refused. Same: no op, nothing moved.
- Committed: the state is written with `pending` = the commit; one `land-commit-files` op (the newest member's
  change ID, through apply, so the guard passes it) moves integration from the tip to the commit; the state is
  written again with the newest member's integration = the commit and no pending. A kill on either side of the op
  is read from the ref (above).
- It stays inside the batch: the next land appends onto it; publish pushes it with the batch; back_out moves
  integration to origin_at_start and drops it with the batch; a repeat of land with the newest member's squash
  answers Landed. Bisect names such a commit as itself (07).
- Hooks: its commit is made through gitio commit_with_hooks (SPEC-gitio "Commit hooks"): pre-commit and commit-msg
  run as git runs them. The committed message is the one commit-msg leaves.
- Same runs no hooks and moves nothing: no commit, no ref, no op, no landing-state write (snapshot may store blobs).
- A refusing hook: Refused(HookedCommitRefusal) with the hook's name, exit code (128 plus the signal for a hook
  killed by one) and output; no commit, no landing-state write, no op, integration unmoved, the folder's index
  untouched.
- Every other refusal: the commit_files steps' own, and snapshot's Paths(e) as CommitFiles(CommitFilesError::Paths(e)).

## back_out_batch(git, refs, actor) -> BatchBackOutAnswer::{BackedOut {change_id, change_ids} | NothingToBackOut}
- `back_out(git, refs, actor) -> BackedOut {change_id} | NothingToBackOut` keeps its pre-G9 answer type (Orc
  #5114). It acts as back_out_batch does and names only the newest member.
- A failed integration test: one op moves integration back to origin_at_start (integration is not in the
  protected list, S-56), with the newest member's change ID. The landing state is removed. BackedOut names every
  member's change ID in landing order (`change_ids`), and the newest member's alone (`change_id`). The squashes and their refs are untouched, so each keeps its change ID.
  Integration already at origin: NothingToBackOut.
- The whole batch goes; there is no partial back-out. The script lands again the members that stand, in the same
  order, as v5.5 §8 step 3 does after a failure and step 4 after OriginMoved. The same applies when a set member
  is Conflicted after members before it landed (§17 step 6: integration goes back to before the set): back out,
  then land again the batch's members that came before the set. No test has run yet at that point, so landing
  them again costs only their merges.

## Tests
ZUT: fast-forward or merge decision; the repeat, resume, append (none onto a tip at origin), fresh, ZoneInBatch and
Busy decisions; state encode/decode, the one-landing form included, and a batch of one written in it.
ZIT: land_batch of another zone's squash while integration is at a landing's tip appends it (three_zones_append_in_order); a squash off the batch tip with integration off origin is Busy and writes nothing (off_tip_is_busy_with_newest_member).
ZIT (G9): three squashes from three zones land as one batch (each a merge onto the one before); a conflicting
middle one moves nothing and the third still appends; a commit_files_with_commit_hooks commit on the batch tip, then the next append
merges onto it; back_out drops all of them; a kill between the state write and the op of the second member, then
recover and repeat, lands it once.
RIT (Nagatha; S-135): fast-forward landing; merge landing after origin moved; conflict moves nothing; a second landing is
Busy; back_out restores integration; a kill between state and op, and after the op, then recover and repeat.

# WO-land-1: squash and would-it-merge

## squash_with_commit_hooks(git, refs, zone, actor, message) -> Result<SquashAnswer, HookedCommitSquashError> (hooks Wuji step 1, Orc #5466, xtkxrpzy; the hookless squash and squash_with_message removed, land uynvrklr; the names as built, ADR 0010)
- `HookedCommitSquashError::{Squash(SquashError) | Refused(HookedCommitRefusal) | Unreadable{part, message}}`.
- SquashAnswer: Made(Squash) | Same(Squash) | Nothing{source} | Conflicted{files}, where Squash is
  {commit, change_id, source, requests}. Made: a new commit; Same: the repeat below; the other two as below.
- origin = tip of `refs.origin_branch`; source = tip of `zone/<zone>`; base = merge_base(origin, source).
  source == base: nothing to squash, says so.
- tree = gitio merge_tree(`--merge-base=<base>`, origin, source), `--attr-source=<origin>` (commit checked first, as
  SPEC-join WO-join-1). This moves the zone's changes, not its files: what landed meanwhile is kept.
  Conflicted: no commit, no ref; the files listed; next step: the zone joins a rebase (after-publish, WO-land-5).
- The commit: that tree, parent origin, made through gitio commit_with_hooks (below). Message: subject `<zone>: <n> requests`, then a blank line and one line `- <request>: <subject>; <subject>` per request (the subjects of
  the commits in base..source carrying that Mortar-Request trailer, in order, joined by "; "; the dash keeps git
  from reading the lines as a trailer block). read_squash reads the requests back from this form (WO-land-20, S-134). Trailers:
  Mortar-Change-Id, Mortar-Zone, Mortar-Squash-Of: <source oid> (S-57).
- Change ID (S-57): read from the commit at `refs/mortar/squash/<zone>` when that ref exists and its commit is not
  an ancestor of origin (the same squash, edited or remade); otherwise new_change_id().
- One op moves `refs/mortar/squash/<zone>` to the new commit. Same tree, parent and message as the commit already
  there: no ref and no op written, that one returned (repeat-safe); the commit made to compare is left unreachable.
- The zone branch is not moved and no zone commit is rewritten.

Hooks (Wuji step 1): `squash_with_commit_hooks`, land's only squash form (the step-1 `squash_with_hooks` and
`HookedSquashError` are gone, ADR 0020), makes its commit through gitio commit_with_hooks (SPEC-gitio "Commit
hooks"), which runs pre-commit then commit-msg on the composed message (with trailers), on every squash that has a commit to make; Nothing and
Conflicted run none. The hooked message is the one compared for Same and the one committed: a commit-msg hook that
rewrites the same way every time still answers Same on a repeat; one that is not deterministic makes every repeat
Made. A refusing hook refuses even a repeat that would have answered Same. A refusal is exit 3, nothing moved, the
hook's output shown. The hooked message must read back: every Mortar-Change-Id a change ID, the last values
of Mortar-Change-Id, Mortar-Zone and Mortar-Squash-Of unchanged, the same request lines; else refused (Unreadable)
before any ref or op is written, the hooked commit left unreachable. The caller holds the land lock while the hooks run. With no hook installed it runs none. A landing merge
(land_batch) runs no hooks.
Test: one refusing pre-commit, one refusing commit-msg.

## The caller's message (M9 G2, S-215)
- squash_with_commit_hooks takes an optional message. Given: the caller's text is the subject and body; then a blank line and the
  `- <request>: ...` lines as above, so read_squash still reads the requests (S-134); then the trailers. Not given:
  the message above. An empty or blank message is refused before any write.
- The change ID rule is unchanged. Same tree, parent and message as the commit at the ref: Same. A new message on an
  unchanged tree: a new commit with the same change ID (codeteam's relabel).

## withdraw(git, refs, zone, actor) -> Withdrawn {commit, change_id} | NothingToWithdraw (M9 G3, S-215)
- One op deletes `refs/mortar/squash/<zone>`, expected old = its commit. The zone branch is untouched (it never
  stood on the squash), so the next squash gets a new change ID.
- Refused, nothing moved: the commit is in origin (published), or it is a member of the batch in the landing state
  (back it out first; M9 G9). No ref: NothingToWithdraw, exit 0 (repeat-safe).
- The answer names the withdrawn commit, so a caller can keep it.

## would_merge(git, refs, squash) -> Yes | No {files}
- merge_tree(integration tip, squash) with `--attr-source=<integration tip>`; no ref moved, no commit made. git merge-tree
  writes tree objects into the store; nothing names them, and maintenance collects them.

## would_merge_with(git, refs, squash, with) -> Clean | Conflicted {step, commit, files} (M9 G7, S-226 (c); added 2026-11-23, Orc #4848)
- Would a landing set land: `squash`, then each of `with` in the order given, each merged onto the result of the
  one before, starting at the integration tip, exactly as successive `mr land`s would land them. It reuses land's
  own landing merge (make_landing_target, through landing_target_for), so its answer predicts `mr land`'s; there is
  no second merge to drift from it.
- Clean: every step merges. Conflicted: the first step that does not, numbered from 1 (`squash` is step 1, `with[0]`
  step 2), with that step's commit and its conflicted files; later steps are not tried.
- No ref moved: whatever objects the merges write are unreferenced, as would_merge's trees are. A squash with no Mortar-Zone trailer is LandError::NoZone, as land_batch answers it. Plain would_merge is
  unchanged.
- land applies no remembered resolutions (those are join's, for a request's own replay), so neither does this: a
  conflict here is one `mr land` would refuse on.

## Tests
ZUT: message building from commit data; the change-ID choice; the repeat decision.
RIT (Nagatha; S-135): a squash keeps origin's newer change and adds only the zone's; a re-squash keeps the change ID;
conflict lists files and moves nothing; would_merge yes and no.

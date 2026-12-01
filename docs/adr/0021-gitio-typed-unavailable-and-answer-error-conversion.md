# 0021: gitio's typed Unavailable check and the answered-tree error's conversion, as built

- Date: 2026-11-30
- Decided by: Designer-Mortar, on gitio's Wuji-2 round 3 step A (zone/gitio a9e2b652; Coord-gitio #6696, Orc
  #6697).
- Spec changed: SPEC-gitio, Step 2.
  - `GitError::is_unavailable() -> bool`: true for exactly the error gitio makes from ccvcslib's Unavailable (no args,
    no code, stderr "git could not be run").
  - `From<TreeWithPathsAnswerError> for GitError`: Refused becomes a refusal with no args and no code, its Display
    text as stderr; Unreadable the same with its message alone; Git(e) is e.
  - Unreadable also covers a tree id ccvcslib gave that `Oid::parse` refuses.
  - `Worktree` derives `Default`.

## Why
- **Names as built** (as ADRs 0010 and 0020). Each is in gitio's step A squash, and the spec names every public form.
- **is_unavailable** gives cli's floor check (SPEC-cli 01, ADR 0017) a typed test in place of matching gitio's
  stderr text, whose doc comment in cli says gitio exported no predicate for it.
- **The From** lets a caller that only passes a GitError on use `?` on `tree_with_paths_answered`, as the
  `tree_with_paths` form it replaces did.
- **Unreadable's id case** is an answer gitio cannot use, like ccvcslib's own unusable answers; it is not git
  failing.

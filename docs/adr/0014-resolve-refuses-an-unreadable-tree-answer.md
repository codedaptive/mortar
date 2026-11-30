# 0014: resolve refuses an Unreadable answer from tree_with_paths_answered

- Date: 2026-11-30
- Decided by: Designer-Mortar, on join's round-2 plan for Wuji step 2 (join #6483; Orc #6485).
- Spec changed: SPEC-join WO-join-3, the resolved tree: tree_with_paths_answered's `Unreadable` makes resolve
  refuse, naming no path, with gitio's message as the reason, and commit nothing. SPEC-snapshot WO-snapshot-5:
  commit_paths answers the same `Unreadable`, and a path that is not UTF-8, as `CommitPathsError::Git`.

## Why
- **The same answer as before.** Before step 2, gitio refused an answer of the wrong shape (an ls-tree listing,
  write-tree's id line) as an untyped Git error, and join's `tree_refusal` read that shape as
  `ConflictedPathRefused` naming no path, with the message as the reason. `Unreadable` is the typed variant that
  mapping waited for (SPEC-gitio, ADR 0011), so join keeps the answer and drops the guess from the error's shape.
- **A refusal, not a failure.** An answer git gives that gitio cannot use comes from the same repository and paths
  each time, so repeating the resolve would not help. A refusal says why and stops, where a Git failure (exit 5)
  tells the caller a repeat is safe. A killed git stays a Git failure.
- **commit_paths keeps its own answer** (snapshot #6514; Orc #6515; SPEC-snapshot WO-snapshot-5). Before step 2,
  snapshot's commit_paths passed that same untyped Git error through as `CommitPathsError::Git`, and it keeps doing
  so for `Unreadable`. A path that is not UTF-8, which tree_with_paths_answered fails as Git (SPEC-gitio), is
  `CommitPathsError::Git` too. So `mr commit-files` reports both as failures, where resolve refuses. Each verb keeps
  what it gave before. Making them agree waits on ccvcslib's own variant, which would also make the case rarer.
- **Where the line falls is gitio's.** gitio tells `Unreadable` from a killed git by ccvcslib's message prefixes,
  so a killed git whose message started with one would read as `Unreadable`. A variant of ccvcslib's own would end
  that, and that ask is already on Bob's next review (ADR 0011).

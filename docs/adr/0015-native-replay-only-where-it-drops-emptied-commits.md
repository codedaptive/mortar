# 0015: native replay only where it drops the commits it empties

- Date: 2026-11-30
- Decided by: Designer-Mortar, on the git 2.46.0 replay proof (Nagatha #6492; Orc #6493; asked in #6273).
- Spec changed: SPEC-join WO-join-1: native replay is used only where it keeps the empty-commit rule. After a clean
  native replay, join compares the empty commits in the result with those in the source range, and takes the
  fallback when the result holds more.

## Why
- **What the proof showed.** On develop 3663593d, with git 2.46.0 first on PATH, ccvcslib's `can_replay` answers
  true and join takes native replay. That replay keeps a commit the replay made empty, so join's replay ZIT fails at
  `crates/join/tests/.../replay.rs:173`, `:192` and `:219` (32 passed, 3 failed, 3 ignored; Nagatha's
  `.test-record-518780cd4a63.json`). git 2.56 drops such a commit, as SPEC-join's empty-commit rule says. 2.46.0 is
  Mortar's floor, so the same join gave two histories.
- **Step 2 opened the gap.** Before step 2, gitio's `replay_available` was false on a git without `--ref-action`,
  so on 2.46 join took the fallback, which keeps the rule. ccvcslib's `can_replay` is true for every git with
  `replay` (ADR 0007), and that note took native replay to be right wherever it runs. The proof shows it is not.
- **Mortar's rule, so Mortar's check.** Dropping a commit the replay empties is Mortar's rule (SPEC-join).
  ccvcslib answers replay as the git it runs does, which is its contract (q56). Asking it to rewrite git's answer,
  or to say a git with replay cannot replay, would move Mortar's policy into the library. Join already has the
  fallback that keeps the rule.
- **A check on the result, not a version.** No proof yet names the first git whose replay drops emptied commits.
  Counting empty commits in the result and the source needs no version table, and stays right for gits not yet
  tried. The cost is reading the commits of a replayed range, and only after a clean native replay.
- **The fallback stays.** ADR 0007 asked Bob whether the fallback, which then never ran, should stay. On the floor
  git it now runs, so it is not dead code.

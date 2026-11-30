# 0011: gitio's conversion as built; tree_with_paths_answered is q59's form

- Date: 2026-11-30
- Decided by: Designer-Mortar, on gitio's return for WO-gitio-ccvcslib-convert (squash ttypmutl; Orc #6383).
- Spec changed: SPEC-gitio "Step 2": a bullet naming `tree_with_paths_answered` as q59's form, and its table row;
  under "where ccvcslib's answer differs", `write_blob_paths` with no paths, `replay_available` on an exit 129,
  `worktree_list` moved out of the non-UTF-8 failures into a bullet of its own, and `worktree_add` taking an
  existing empty folder and a relative folder. SPEC-join WO-join-3 and SPEC-snapshot WO-snapshot-5 name
  `tree_with_paths_answered`.

## Why
- **q59's form.** ccvcslib gives a git killed by a signal and an answer from git it cannot use the same shape.
  Join reads the second as an answer of the wrong shape, not as a failed git, so gitio built a form that keeps them
  apart, and every caller of q59 moves to it once. gitio tells them apart by the words of ccvcslib's message for
  now. A variant of ccvcslib's own would end that; since gitio works without it, asking for one is left for Bob's
  next review.
- **The differences as built.** v0.4.1 answers these as written, and the callers adapt:
  - `write_blob_paths` with no paths has nothing to write.
  - A git that exits 129 to `replay -h` without replay's usage is how join's fallback test stands in for a git
    without replay, so it reads as no replay.
  - `worktree_list` reads worktree paths as text: a path that is not UTF-8 is read with U+FFFD rather than failing,
    and a line break cuts the path. Only a Linux repository can hold the first; the second needs a folder path with a
    line break in it. Whether to ask ccvcslib to read the list NUL-separated is left for Bob's next review.
  - `worktree_add` sets an existing empty folder aside and puts it back when the add fails, as ADR 0008 has it make
    the missing parents. Neither is a git run, and callers see git's behaviour, so no ccvcslib change is asked.

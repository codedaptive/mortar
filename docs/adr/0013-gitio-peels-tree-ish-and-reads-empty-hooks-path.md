# 0013: gitio peels a tree-ish before q61, q62, q63 and q74, and reads an empty core.hooksPath

- Date: 2026-11-30
- Decided by: Designer-Mortar, on gitio's G7 rework for Wuji step 2 (WO-gitio-convert-g7; gitio #6447, squash
  0f0c84c4; Orc #6448, #6449).
- Spec changed: SPEC-gitio Step 2, "Where ccvcslib's answer differs": two new items, the peel and the empty
  `core.hooksPath`; the table rows for set_index, folder_move, write_blob_paths and commit_with_hooks (each after the
  q59 peel), and for hooks_path, which now names `hooks_path_configured` too.

## Why
- **The peel.** Before step 2, gitio's set_index, folder_move and write_blob_paths ran read-tree or checkout, which
  take any tree-ish, and their callers pass commits. ccvcslib's q61, q62, q63 and q74 refuse an id that is not a
  tree's (`git_check_tree.rs`; its SPEC-wuji-questions names a `tree` in each, and q74 section 2 says a non-tree id
  is `Failed`), so the conversion broke those callers at G7. gitio now peels the id with q59 (no paths), which takes a commit. That costs three read-only git runs per
  id, on a temporary index. commit_with_hooks takes the same peel, although develop refused a commit there too: one
  rule for the four is plainer than an exception, and no caller depends on the refusal.
- **The empty core.hooksPath.** land's guard check refuses an empty value (SPEC-land 06: "empty fails closed"), and
  it reads the value through gitio. q47 resolves the folder before it reads the value, and git refuses an empty value
  there, so q47 fails whole. gitio reads that one failure (exit 128, git's "The empty string is not a valid path") as
  the empty value, and the guard refuses it with its own reason and next step. The text was proved on git 2.56. On a
  git that words it otherwise, the read is a Git failure, and the guard install still writes nothing.
- **Not ccvcslib bugs.** ccvcslib's spec asks for a tree in q61 to q63 and q74, and git itself refuses an empty
  core.hooksPath, so neither contradicts ccvcslib's contract, and q47 refuses only what git refuses. Asking ccvcslib to take a tree-ish in
  q61, q62, q63 and q74, and to answer `configured` for an empty value, would let gitio drop `peeled_tree.rs` and
  `hooks_path_configured_from_vcs.rs`. Each is a change to ccvcslib's contract, and Wuji step 2 does not wait on
  either, so both go to Bob's next review with the earlier ccvcslib asks (ADR 0011).

# SPEC gitio, third order (Designer-Mortar, 2026-11-13)

Same rules as SPEC-gitio.md (one wrapper + one pure parser each; Returns governs; `--end-of-options`, `--`; S-10..S-12).
Needed by oplog 1b (S-14), folders, snapshot and join.
Since Wuji step 2 each operation below asks the ccvcslib question SPEC-gitio.md's "Step 2" table names; the
Returns column still governs, and the git column says how ccvcslib answers.

## WO-gitio-3: more typed operations
| Operation | git | Returns |
|---|---|---|
| read_ref | `show-ref --verify <full refname>` (git 2.56: absent = exit 128 with `fatal: '<name>' - not a valid ref`; exactly that text is None, any other failure an error; git gives the same answer for a corrupt ref, so read_ref cannot tell the two apart) | Option<Oid>; full names only, never short-name lookup (S-14) |
| check_ref_format | `check-ref-format <full refname>` (exit 1 = bad, an answer) | bool |
| git_dir | `rev-parse --path-format=absolute --git-dir` in a folder | the folder's own git dir (per worktree) |
| head | `symbolic-ref -q HEAD` and `rev-parse HEAD` in a folder | (Option<branch ref>, Option<Oid>) |
| commit_info | `log -1 -z --no-show-signature --encoding=UTF-8 --date=raw --format=%H%x00%T%x00%P%x00%an%x00%ae%x00%ad%x00%B --end-of-options <commit> --` | tree, parents, author (name, email, raw date; never rewritten by .mailmap, and passed back to commit_tree unchanged), message (WO-gitio-3c, for join's replay). The author is returned as git printed it; an empty date is passed through as empty and never refused here, since snapshot reads tree and parents through this call (S-43, replacing S-42) |
| rev_list | `rev-list --reverse --topo-order <base>..<tip>` | Vec<Oid>, oldest first |
| merge_base | `merge-base <a> <b>` (exit 1 = none) | Option<Oid> |
| patch_id | `diff-tree -p --root --diff-merges=first-parent <commit>` with every option, config and environment that shapes the patch text pinned, piped in memory to `patch-id --stable` (M7, published 5ce49414) | Option<PatchId>: the change against the first parent (a root against the empty tree); None for an empty change; the same change on any base gives the same ID, whatever the message, author or dates; a git failure is an error, never None |
| sparse_add | `sparse-checkout add -- <paths>` (updates the folder's files itself) | ok; an empty path or one holding a line break is refused before git (git writes it raw and the folder silently leaves cone mode); sparse_set refuses the same |
| sparse_list | `-c core.sparseCheckoutCone=true sparse-checkout list` (C-quoted lines, unquoted by the parser) | Vec<path>; a folder not in cone mode is refused, never read as paths |
| folder_move | `update-index -q --unmerged --refresh`, then `read-tree -m -u --end-of-options <old> <new>` in a folder (two-tree merge; index and files move, HEAD does not; refuses if a local change, staged change or untracked file would be lost) | Moved, or Refused(paths) with nothing changed; git 2.56 names only the first refusing path. An untracked file in the way that is not ignored is Refused; an ignored one is overwritten, as git does (an ignored file is outside Mortar's record of work: snapshots leave it out, so it is never saved and not protected here) (S-55) |
| status_paths | `status --porcelain=v2 -z --untracked-files=all --no-renames` in a folder (a rename is its old path deleted and its new path added, as changed_files) | changed, untracked, conflicted paths |
| write_blob_paths | `checkout --end-of-options <tree> -- <paths>` in a folder, `GIT_LITERAL_PATHSPECS=1` | ok: the tree's version of the named paths in the files and the index, over local edits; an empty list is refused before git; a path the tree lacks is git's error and nothing is written |
| tree_entry / blob_bytes | `ls-tree -z --full-tree --end-of-options <tree> -- <path>` / `cat-file blob <oid>` | Option<blob Oid> (None when the path is missing; a folder path refused) / the bytes unchanged |
| attr_check | `--attr-source=<commit> check-attr -z merge -- <paths>` | Vec<(path, value)>, one per path in order. A commit id naming no object exits 0 with every value `unspecified` (git 2.56), so the caller passes a commit it has checked |
| maintenance | `maintenance run --task=gc` | ok; also ok, silently, when another maintenance holds git's lock |
| tree_with_paths | temporary index (`GIT_INDEX_FILE`): `read-tree <base>`, each path set to `<from>`'s entry or removed when `<from>` lacks it, `write-tree` | tree Oid: `base` with the named paths taken from `from`; no folder or real index touched (S-50, WO-gitio-10, for resolve). Refused before any temp index: a path that is a folder in `from`; a path `from` lacks that is a folder in `base`; overlapping paths; a path not spelled as git stores it (leading or trailing `/`, an empty, `.` or `..` part); an empty path or one holding NUL |
| set_index | `read-tree --end-of-options <tree>` in a folder, on its real index, no `-m`, no `-u` | ok: the folder's index is that tree; files and HEAD untouched; repeat-safe; a sparse folder keeps its skip-worktree bits (S-33, for save) |

## Tests
As SPEC-gitio.md: parsers in ZUTs on captured bytes; each operation in gitio's ZITs on a throwaway repo (S-135),
including folder_move refusing over a local edit and read_ref never resolving a short name.

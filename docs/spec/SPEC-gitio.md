# SPEC gitio (Designer-Mortar, 2026-11-13)

Governed by: MISSION-mortar-2026-11-11.md (Layout; Fixed inputs; "runs git as a program, links no git library"),
6-TO-FORGE-branch-flow-v5.5.md §2 (the git way for each operation), PLAN-finish-wuji step 2. gitio is the only
crate through which Wuji reaches git, and it reaches git only through ccvcslib (below). Depends on ccvcslib and std
(a crate for temp dirs is allowed in dev-dependencies only).

## Step 2: gitio asks ccvcslib (ADR 0003)
- **The pin.** The workspace depends on `ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag =
  "v0.6.0" }` (ADR 0036). Only gitio uses it. ccvcslib's `docs/spec/SPEC-wuji-questions.md` at that tag is the
  contract for each question below; this spec does not repeat it. v0.6.0 is the first tag whose atomic push (q69a)
  carries the operation label and whose `files_as_tree` (q57) takes a partial copy's files ("An atomic push" and
  "`snapshot_tree_excluding`" below). v0.5.0 is a step on the way to it.
- **What gitio is now.** gitio keeps Wuji's types (`Oid`, `GitError`, the typed answers) and the operations below,
  with their names and with the Returns of the tables further down. Each operation asks the ccvcslib question
  named in the table and converts the answer. gitio builds no git argument list. The one text from git it reads
  is the version line: `Version::parse` reads the release from q71's `found` ("The version", below). The request
  builders (`*_request.rs`, `*_requests.rs`), the parsers (`read_*.rs`) and the runner (WO-gitio-1) are gone.
  The rules ccvcslib's spec gives every question are ccvcslib's, and gitio drops its own copy of each: full ids
  and full ref names, nothing caller-given read as an option, reads that write no index, stored objects only, the
  time limits, the clearing of inherited git variables, and the cap of min(CPUs, 8) git processes per user (its
  section 6).
- **The four that waited ask v0.4.1** (ADR 0009), which answers them as gitio's own runs did. `set_index` (q61)
  sets the index whatever the folder's files hold. `folder_move` (q62) refreshes, then checks with a dry run with
  sparse checkout off, then moves, so an untracked file in the way is refused in a partial folder too.
  `tree_with_paths_answered` (q59) and `write_blob_paths` (q63) take a path starting with `-`.
- **`tree_with_paths_answered` is q59's form** (ADR 0011). `tree_with_paths_answered(base, from, paths) ->
  Result<Oid, TreeWithPathsAnswerError>`, where `TreeWithPathsAnswerError::{Refused(TreeWithPathsRefusal) |
  Unreadable{message} | Git(GitError)}`: Refused is q59's refusal of the paths, Unreadable an answer from git that
  ccvcslib cannot use or a tree id ccvcslib gave that `Oid::parse` refuses, and Git every other failure, a git
  killed by a signal included. It answers the tree and the refusals its Returns cell in SPEC-gitio-3 gives. It
  replaced `tree_with_paths` and `tree_with_paths_typed`. A caller
  that wants only a `GitError` converts with `From<TreeWithPathsAnswerError> for GitError`: Refused becomes a
  refusal with no args and no code, the refusal's Display text as stderr; Unreadable the same with its message
  alone; Git(e) is e.
- **A git that could not be run.** ccvcslib's Unavailable (no git on an absolute PATH entry, one that did not
  start, one stopped before it answered) is a `GitError` with no args, no code and stderr "git could not be run".
  `GitError::is_unavailable() -> bool` is true for exactly that error, so a caller (cli's floor check, SPEC-cli 01)
  tells it apart without matching the text.
- **`Git` is the repository folder only.** `program` and `env` are gone. ccvcslib runs the first `git` file on the
  absolute entries of `PATH`, and keeps running that file while it exists, in every thread of the process (its
  `git_program.rs`). It takes no environment from its caller except the one operation label (q72, below). So a git
  shim cannot be given to one call or one test thread. A test that needs one (a kill at the Nth ref update, an old
  git) runs Wuji as a child process with the shim first on `PATH`.
  With the two fields gone, a test that set them does not compile, so none passes without its shim.
- **Where ccvcslib's answer differs** from a Returns cell below, ccvcslib's governs and the caller adapts. Known:
  `write_blob_paths` (q63) refuses a path the tree lacks with nothing written, and with no paths writes nothing and
  succeeds; a deletion pushed (q69) names the
  remote's expected id (`At(id)`); `changed_files` (q2) answers a path that is not UTF-8 with U+FFFD in place of
  each byte that is not. Such a path names no file in the folder, so the size cap and the formatter pass over that
  file (it is saved whatever its size), and an overlap report names it with U+FFFD. A hook refusal (q74) carries
  one output and the hook's exit code (below). Also known (ADR 0007):
  - `replay` takes the tip as a full ref name (q56's `tip_ref`). `replay_available` (q56 `can_replay`) is true for
    any git with a `replay` command, whose moves ccvcslib reads with or without `--ref-action`, and every git at or
    above the 2.46.0 floor has one. A git that exits 129 to `replay -h` without printing replay's usage has none:
    q56 answers it as a failure with exit 129, and `replay_available` reads that as false.
  - `commit_info` (q39) re-encodes the message of a commit that names another encoding to UTF-8, and reads its
    person lines as git's reader does, so a line with no date gives an empty date.
  - A path that is not UTF-8 fails as a Git failure, with no ref moved: in `merge_tree` (q55), `index_tree` (q58),
    `tree_with_paths_answered` (q59), `write_blob_paths` (q63), `worktree_add` (q64) and `worktree_remove` (q67),
    and a `core.hooksPath` that is not UTF-8 in `hooks_path` (q47). Only a Linux repository can hold one: file names
    on macOS (APFS) and Windows are Unicode.
  - `worktree_list` (q38) reads a worktree path that is not UTF-8 with U+FFFD in place of each byte that is not,
    and cuts a path holding a line break at the break (ADR 0011).
  - `worktree_add` (q64) refuses a folder whose parent does not exist, where git makes it, and an existing empty
    folder, which git uses. gitio's `worktree_add` makes the missing parent folders first and sets an existing empty
    folder aside, putting it back empty when q64 fails, then asks q64, so its callers see git's behaviour (ADR 0008,
    ADR 0011). It takes a relative folder from the repository folder, as `worktree_remove` (q67) does.
  - A name starting with `-` is refused by `worktree_add` (q64) and `sparse_set`, `sparse_add` (q66). q64's branch
    is a full ref Wuji names and its folder an absolute path, so Wuji never meets it; q66's folders come from
    the team's config, and one starting with `-` is a Git failure naming it.
  - `update_refs` (q52) refuses, before git runs, a delete that expects the ref absent (a move that changes
    nothing) as a Git failure. Undo and restore leave such a move out.
  - `set_index` (q61), `folder_move` (q62), `write_blob_paths` (q63) and `commit_with_hooks` (q74) take any id
    git's read-tree takes: a commit, an annotated tag or a tree. Those four questions refuse an id that is not a
    tree's, so gitio first peels the id to its tree with q59 (the id as base and from, no paths), then asks. An id
    that names no object, or a blob's, is a Git failure (ADR 0013).
  - `hooks_path_configured` (q47's `configured`, which land's guard check reads) answers `Some("")` for an empty
    `core.hooksPath`. q47 fails there, as git does ("The empty string is not a valid path"), and gitio reads that
    failure as the empty value, so the guard check refuses it as it refuses every value it does not pass (SPEC-land
    06) (ADR 0013).
- **The op label.** An op's ref moves and its pushes carry ccvcslib's operation label (q72) `WUJI_OP=<op id>` on
  q52 and q69, through gitio's `update_refs_labelled` and `push_labelled` (`update_refs` and `push` are the same
  with no label). A folder's branch attach (q53) carries no label: the guard checks only the origin and integration
  branches, never HEAD.
- **An atomic push** (ADR 0031; Coord-gitio's form, #7820). `push_labelled`'s request takes `atomic`: true pushes
  every ref in `refs` or none, as `git push --atomic` does, through ccvcslib's atomic push (q69a, which takes
  `label: Option<&OperationLabel>` from v0.6.0) carrying the q72 label as q69 does (ADR 0036). Until gitio's
  atomic-push order is built on v0.6.0, nothing pushes atomically and land WO-land-10's publish waits.
  One ref refused is every ref refused, and each
  ref's outcome says so. A remote that does not take atomic pushes is a Git failure naming that, never a push of
  the refs one by one. publish uses it for the branch and its evidence refs (SPEC-land 04, 10); every other push
  is as before, `atomic` false. The guard hook reads the label as before. The guard hook's own git calls take no slot,
  since ccvcslib marks the git it starts (`CCVCSLIB_IN_GIT`), so a guarded write cannot deadlock on the cap.
- **`object_bytes` reads stored objects** (ADR 0031; for SPEC-land 10's `evidence_for`).
  `object_bytes(ids: &[Oid]) -> Result<Vec<Vec<u8>>, GitError>` asks q14 `stored_contents`. Returns: the bytes of
  each id's stored object, in the order given, a repeated id answered each time; no ids is an empty answer and
  runs nothing; an id with no stored object is a GitError (git's message as its stderr) and fails the whole call,
  so a caller that must tell one unreadable object from the rest asks once per object. Tests: a ZIT
  (`tests/typed/object_bytes.rs`): bytes that are not UTF-8 come back exactly; order and repeats are kept; an
  empty list is empty; an absent id is a GitError. No ZUT: it converts nothing of its own (errors through
  `From<VcsError>`).
- **`write_blob` and `tree_of_files` write an evidence record's objects** (ADR 0037; for SPEC-land 10's
  `record_evidence`). Both write objects only: no ref moves, and the folder's own index and files are untouched.
  - `write_blob(bytes: &[u8]) -> Result<Oid, GitError>` asks q76 `write_blob`. Returns: the id of a blob holding
    `bytes` exactly as given, with no filter, attribute or line-ending conversion; empty bytes are the empty blob.
  - `tree_of_files(files: &[(String, Oid)]) -> Result<Oid, GitError>` asks q77 `tree_of_entries`, each pair a
    plain file (q77's `File` kind) at that path with that blob, folders made from the paths' parts. Returns: the
    id of the tree holding exactly those files; no files is the empty tree. A path q77 refuses (empty, a NUL, a
    leading or trailing `/`, an empty, `.` or `..` part, given twice, or also another file's folder) is a GitError
    naming it, before git runs; a blob the store lacks is a GitError with git's message. It takes plain files only,
    since an evidence record holds nothing else; a caller that needs another kind asks the designer.
  - Tests: ZITs (`tests/typed/write_blob.rs`, `tests/typed/tree_of_files.rs`): bytes with a NUL, CR LF and no
    final line feed read back the same through `object_bytes`; empty bytes give the empty blob; `evidence.json` and
    an `attachment` under a folder read back through `tree_entry` with their blob ids; no files give the empty
    tree; a refused path and an absent blob are GitErrors; the folder's index is byte-equal after each. No ZUT:
    neither converts anything of its own beyond naming q77's `File` kind (errors through `From<VcsError>`).
- **The version.** `version()` becomes q71 `system_version`, and its `meets_write_floor` is the floor check. cli
  still checks once per run as SPEC-cli 01 says: before any verb that runs git, and exit 3 under 2.46.0.
- **The two runs outside gitio move in.** folders' `make/attach_head.rs` asks q53 `put_on_branch`, and land's
  `guard/check_hooks_path.rs` reads q47 `hooks_folder` (its `configured`), each through a gitio operation. After this,
  no crate but gitio names ccvcslib, and no production code starts `git`.
- **ccwuji disk's object quarantine goes.** ccvcslib clears an inherited `GIT_OBJECT_DIRECTORY`, so `ccwuji disk`'s
  joined check (q57) writes the folder's blobs into the repository's store, as `ccwuji status`'s check already does.
  They are the blobs a save would write; those no ref reaches, git prunes.
- **The commit hooks ask q74 `commit_with_hooks`** (Bob's answer to W4, 2026-11-29; ADR 0006). gitio's
  `commit_hooks` and the runner pieces it kept are gone; gitio's `commit_with_hooks` asks q74 and answers as "Commit
  hooks" below says. ccvcslib runs pre-commit and commit-msg with `git hook run` on a private index holding the
  tree, then makes the commit with `commit-tree`, touching no working folder and moving no ref. Wuji's hooked
  commits keep their shape: built from a tree with chosen parents (outside any working copy for a squash), their
  refs moved through the op log with the intent written first, a zone or integration folder's other staged entries
  kept.
- **`snapshot_tree_excluding` asks q57 `files_as_tree`** (ADR 0006; the name as built, ADR 0007). q57 leaves its
  excludes out while adding, so nothing under an excluded path is read or hashed, and every entry the base holds
  under one stays as the base has it. gitio's `snapshot_tree_excluding(base, excludes: &[Exclude])`, run with the
  `Git` of the folder's top, answers the tree's id with the folder's own index untouched. It replaced `snapshot_tree`.
  In a partial (cone) folder (v0.6.0, ADR 0036): an entry of the base outside the cone that is absent from disk keeps
  the base's value, never taken as deleted; a file on disk outside the cone is taken as any other file is; and the
  answer is never a failure for a path outside the cone. So a new file outside a request folder's cone reaches save's
  check, which refuses it as outside the request's paths (SPEC-cli 02, exit 3).
  It takes gitio's own `Exclude`, converted to q57's:
  - `Folder(name)`: a folder of that name (one or more path parts, such as `build/out`), at the top and at any
    depth, with everything under it;
  - `Path(path)`: one exact path from the top, never the files under a folder of that name, so a refused file that
    replaced a folder the base holds does not bring that folder's old files back.

  Both are literal: no character in them is a pattern. snapshot passes `Folder` for `target`, `node_modules`,
  `.build` and each name in its caller's list, and `Path` for each file refused for its size; its pathspec forms
  (`<d>/`, `*/<d>/*`, `:\<path>`) go. An exclude q57 refuses (an empty, `.` or `..` part, a leading or trailing
  `/`, a NUL) is a Git failure naming it.
- **`worktree_list` derives what q38 does not answer** (ADR 0004). q38 gives each working copy's root, revision
  and branch. gitio's `Worktree` keeps its fields:
  - `prunable` is true when the root no longer exists on disk;
  - `bare` is true for the entry that is the shared store itself, with no working copy (q7, q8, q34);
  - `detached` is true when there is no branch.
  The callers skip bare and prunable entries because those folders cannot be used, and these answers serve that.
  `locked` is dropped, since no caller reads it. `Worktree` derives `Default`, so a caller or test builds one
  naming only the fields it reads.
- **Test fixtures** (testkit and each crate's test helpers) keep running git directly to build throwaway
  repositories. They do it through their own helper, not gitio.

| gitio operation | ccvcslib question |
|---|---|
| rev_parse | 1 `resolve_revision` |
| common_dir, toplevel, git_dir | 7 `shared_store`, 8 `working_copy_root`, 34 `own_store` |
| read_ref, list_refs, check_ref_format | 31 `ref_value`, 32 `refs_under`, 33 `is_valid_ref_name` |
| head | 35 `checked_out` |
| update_refs | 52 `move_refs` |
| merge_tree | 55 `merge_trees` |
| commit_tree | 54 `commit_tree` |
| object_bytes | 14 `stored_contents` |
| write_blob, tree_of_files | 76 `write_blob`, 77 `tree_of_entries` |
| commit_info, rev_list, first_parent_list | 39 `commit_details`, 40 `commits_between`, 41 `first_parent_line` |
| merge_base, is_ancestor | 42 `merge_base`, 43 `is_ancestor` |
| patch_id | 44 `change_identity` |
| range_diff, range_diff_ranges | 45 `series_comparison` |
| changed_files | 2 `changed_between` |
| tree_entry, path_kind | 46 `tree_entry` |
| status_paths | 36 `working_copy_changes` |
| sparse_list; sparse_set, sparse_add | 37 `partial_paths`; 66 `choose_paths`, `add_paths` |
| worktree_list | 38 `sibling_working_copies`, with bare, prunable and detached derived (above) |
| worktree_add, worktree_fill, worktree_remove | 64 `make_empty_working_copy`, 65 `fill_working_copy`, 67 `remove_working_copy` |
| index_tree, tree_with_paths_answered | 58 `index_as_tree`, 59 `tree_with_paths` |
| snapshot_tree_excluding | 57 `files_as_tree` |
| set_index, folder_move, write_blob_paths | 61 `set_index`, 62 `move_working_copy`, 63 `write_paths_from`, each after 59 `tree_with_paths` with no paths (the peel, above) |
| replay, replay_available | 56 `replay_onto`, `can_replay` |
| trailers, with_trailers | 48 `message_trailers`, 60 `message_with_trailers` |
| hooks_path, hooks_path_configured | 47 `hooks_folder` (its `folder`, its `configured`) |
| ls_remote, remote_push_urls | 49 `remote_refs`, `remote_push_urls` |
| fetch_ref, push | 68 `fetch_ref`, 69 `push_refs` |
| disk_usage_only, output_chars | 50 `bytes_only_reached_by`, 51 `listing_size` |
| maintenance | 70 `pack_store` |
| version | 71 `system_version` |
| folders' attach_head | 53 `put_on_branch` |
| commit_with_hooks | 74 `commit_with_hooks`, after 59 `tree_with_paths` with no paths (the peel, above) |

- **Tests for step 2.** ZUTs of gitio's conversions, on ccvcslib answers built in the test. gitio's ZITs that
  prove git's behaviour go when the operation moves: ccvcslib's own tests (`tests/vcs`) now prove it. The callers'
  tests in folders, snapshot, join, land and cli stay, and prove Wuji works on ccvcslib.

## Step 3: paths on Windows (ADR 0026)
- **`git_path(path: &Path) -> PathBuf`**: the form of a canonical path that git accepts as an argument. On Windows
  std's canonicalize answers verbatim paths, which git refuses, so `\\?\C:\x` becomes `C:\x` and
  `\\?\UNC\server\share\x` becomes `\\server\share\x`. Every other path comes back unchanged: a
  `\\?\Volume{GUID}\...` path and one that is not valid UTF-8 included. On other platforms it is the identity.
- **Every canonical path goes through it** before it is handed to git or compared with a path git gave. `common_dir`
  answers its canonicalized store through `git_path`, so it compares equal to `git_dir`'s answer for the main
  worktree.
- **Folder paths in Windows' form.** On Windows each folder path gitio reads from git is answered with a backslash
  for each forward slash, as `common_dir` already is: `toplevel`, `git_dir`, a `worktree_list` entry's path and
  `hooks_path`. A path inside the repository (`changed_files`, `status_paths`, a tree entry) keeps git's forward
  slash; a remote URL stays as git gives it; `hooks_path_configured` stays as written in the config. Elsewhere the
  answers are unchanged.
  - A path that is not valid UTF-8 is answered unchanged: no slash in it is converted.
  - A `worktree_list` entry's `prunable` (its folder gone from disk) is judged on the path as git printed it,
    before the conversion, not on the converted one.
- **Tests.** ZUTs of `git_path` and of the slash conversion, written to hold on every platform (SPEC-platforms
  "Portable by design").

The sections below describe each operation as built before step 2. Their Returns still govern gitio's answers.
Their git commands and runner rules now say how ccvcslib answers, and gitio no longer carries them.

## WO-gitio-1: the runner
- `Git` value: path to the git binary (default `git` on PATH), the repository dir (passed as `-C`), extra env.
- `run(args, opts) -> Output{status, stdout: Vec<u8>, stderr}`; opts: stdin bytes, extra env (e.g. `GIT_INDEX_FILE`),
  cwd override. Never a shell; args as a list.
- Every run: clears inherited `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_NOGLOB_PATHSPECS`, `GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`,
  `GIT_ICASE_PATHSPECS` (WO-gitio-4) unless the caller sets them (Wuji runs inside git hooks, which set them);
  sets `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0` for read commands. This list is gitio's runner
  before step 2. Since step 2, ccvcslib removes inherited git variables by its own list (its section 6) on every
  run, whether or not Wuji's caller set them.
- `GitError{args, code, stderr}`: one error type; a non-zero exit is an error unless the caller says which codes
  are answers (merge-tree's 1 is an answer, not an error).
- `Oid`: validated hex id, 40 (sha1) or 64 (sha256) chars.
- `version()` parsed to (major, minor, patch). Minimum 2.46.0 (S-192, 2026-11-19; was 2.40, which a real 2.40.1
  disproved): the highest version a shipped path assumes. `merge-tree` with `--attr-source` works from 2.43 (2.42.0
  crashes on it), `replay` with it from 2.44, and 2.46.0 is the first git that sends a symref write to the
  reference-transaction hook (as `ref:<target>`, which land's guard reads; 2.45.x sends none). Proved by building
  2.40.1, 2.42.0, 2.43.7, 2.44.0, 2.45.0, 2.45.4, 2.46.0 and 2.56.0 (WO-gitio-git-floor). Under it, a refusal naming
  the git found and the floor; cli calls it once per run (SPEC-cli 01, Folder context). This Mac has 2.56 (the mission says 2.54; same features).

## WO-gitio-2: typed operations (each a thin wrapper and a pure parser)
| Operation | git | Returns |
|---|---|---|
| rev_parse | `rev-parse --verify -q <rev>^{commit}` | Option<Oid> |
| common_dir / toplevel | `rev-parse --path-format=absolute --git-common-dir`, `--show-toplevel` | absolute paths |
| list_refs | `for-each-ref --format=%(objectname) %(refname) <prefix>` | Vec<(Oid, refname)> |
| update_refs | `update-ref --stdin -z` with `start`/`update <ref> <new> <old>`/`prepare`/`commit` | ok, or which ref was not at its expected value |
| merge_tree | `--attr-source=<commit> merge-tree --write-tree -z --name-only [--merge-base=<b>] <a> <b>` | Clean(tree) or Conflicted(tree, files); files may name a path absent from the tree (rename/rename; S-50) |
| commit_tree | `commit-tree <tree> -p <p>... ` message on stdin; author/committer via env | Oid |
| set_index(tree) | `read-tree <tree>` into the index named (the worktree's own, or a temp one via `GIT_INDEX_FILE`), then `sparse-checkout reapply` when `core.sparseCheckout` is true; bare: read-tree only | ok; working files untouched |
| worktree_add / list / remove | `worktree add --no-checkout -b`/`--detach`, `worktree list --porcelain -z`, `worktree remove` | paths, heads |
| sparse_set | `sparse-checkout set --cone <paths>` then `checkout` in that folder | ok |
| replay | `--attr-source=<commit> replay --ref-action=print --onto <new> <old>..<tip>` (the caller gives the attribute source; S-39, WO-gitio-6), plus `replay_available()` probe: false on a git without `--ref-action` (newer than the floor), and join's fallback runs (S-12) | the update-ref lines, parsed |
| range_diff | `range-diff --no-color <base>..<a> <base>..<b>` | text |
| range_diff_ranges(base1, tip1, base2, tip2) | `range-diff --no-color <base1>..<tip1> <base2>..<tip2>` (two ranges with their own bases; S-77, WO-gitio-15) | text |
| trailers | `interpret-trailers --no-divider --parse` / `--trailer k=v` (S-10) | Vec<(key, value)> / message |
| changed_files | `diff --name-only -z --no-renames <a> <b> --` | Vec<path> |
- Every operation passes `--end-of-options` before caller-supplied revisions and `--` before paths, so no argument
  is read as an option. Where this column and Returns differ, Returns governs; flags that make it true are in scope (S-11).
- The replay fallback (merge-tree + commit-tree per commit) is join's, not gitio's.
- gitio never decides policy: no ref names, no expected-value choices of its own.

## Commit hooks (Wuji step 1; on ccvcslib q74 since step 2, ADR 0006)
- `Git::commit_with_hooks(tree, parents, message, author, committer) -> Result<HookedCommitOutcome, GitError>`;
  `HookedCommitOutcome::{Committed{commit, message} | Refused(HookedCommitRefusal{hook, code, output})}` (the names
  as built, ADR 0007). author and committer as commit_tree takes them. gitio's step-1 `commit_hooks`, its
  `HookRefusal` and the runner pieces they use are gone.
  - `Committed`: the commit of `tree` and `parents` with the message as commit-msg left it, and that message, so
    the caller can read its trailers. No ref moved.
  - `Refused`: `hook` is pre-commit or commit-msg; `code` is the hook's exit code (`i32`; 128 plus the signal for a
    hook killed by one); `output` is its stdout then its stderr as one text, as git gives them back. Nothing
    committed.
- How the hooks run is q74's (ccvcslib section 9): git finds and runs them (`core.hooksPath`, relative or not, else
  the common store's `hooks/`; a missing or non-executable hook skipped), at the work-tree top (bare: the git dir),
  on a private index holding `tree` (a sparse folder's out-of-cone paths skip-worktree, so a hook's `git status`
  shows nothing deleted), with `GIT_EDITOR=:` and the user's locale. pre-commit first; its refusal skips
  commit-msg. The folder's own index and files are never written. No time limit, and the hooks take no slot. The
  commit holds `tree` whatever a hook adds to the index. No skip flag.
- A caller that does not use the commit leaves it unreachable, and git's gc reaps it: squash's Same and
  Unreadable, and a save whose commit-msg dropped or changed a Wuji trailer (it commits again with commit_tree).
- Callers: ccwuji save (and the save ccwuji join makes of unsaved work first; refused: no commit, no branch move, no
  save op, the index as it was; the safety snapshot taken before it stands, nothing joined), ccwuji commit-files (zone
  and integration folders) and land squash make their commit with it. On `Refused` (save: no commit, no branch move,
  no save op, the index as it was; the safety snapshot taken before it stands; the others move nothing): cli exit 3,
  the hook's output shown. ccwuji snapshot, replays, resolved commits, partner merges, landing merges and
  remake_orphans run no hooks (snapshot is the end-of-turn safety copy; the rest carry no new content, as git rebase
  and merge).
- Tests: ccvcslib's prove how the hooks run. The callers' tests stay: a refusing pre-commit and a refusing
  commit-msg, each with nothing committed; a commit-msg edit kept.

## Tests
- ZUT (coders, test-writer): argument building and every parser, on captured git output bytes. No git process in a ZUT.
- ZIT (gitio's test-writer, real git on throwaway repos; S-135): each operation against a throwaway repo made by a test helper (`TestRepo`: tempdir,
  `git init`, removed on drop). Include: merge_tree conflict lists; `merge=union` honoured only with --attr-source;
  update_refs refusing on a stale expected value with nothing moved. snapshot's ZITs prove that a snapshot
  leaves the folder's index byte-equal.

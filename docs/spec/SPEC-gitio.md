# SPEC gitio (Designer-Mortar, 2026-11-13)

Governed by: MISSION-mortar-2026-11-11.md (Layout; Fixed inputs; "runs git as a program, links no git library"),
6-TO-FORGE-branch-flow-v5.5.md §2 (the git way for each operation), PLAN-finish-wuji step 2. gitio is the only
crate through which Wuji reaches git, and it reaches git only through ccvcslib (below). Depends on ccvcslib and std
(a crate for temp dirs is allowed in dev-dependencies only).

## Step 2: gitio asks ccvcslib (ADR 0003)
- **The pin.** The workspace depends on `ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag =
  "v0.3.0" }`. Only gitio uses it. ccvcslib's `docs/spec/SPEC-wuji-questions.md` at that tag is the contract for
  each question below; this spec does not repeat it.
- **What gitio is now.** gitio keeps Wuji's types (`Oid`, `GitError`, the typed answers) and the operations below,
  with their names and with the Returns of the tables further down. Each operation asks the ccvcslib question
  named in the table and converts the answer. gitio builds no git argument list and parses no git output. The
  runner (WO-gitio-1), the request builders (`*_request.rs`, `*_requests.rs`) and the parsers (`read_*.rs`) go, except
  what the commit hooks still use (below). The rules ccvcslib's spec gives every question are ccvcslib's, and gitio
  drops its own copy of each: full ids and full ref names, nothing caller-given read as an option, reads that
  write no index, stored objects only, the time limits, the clearing of inherited git variables, and the cap of
  min(CPUs, 8) git processes per user (its section 6).
- **`Git` is the repository folder only.** `program` and `env` go. ccvcslib runs the first `git` file on the
  absolute entries of `PATH`, and keeps running that file while it exists, in every thread of the process (its
  `git_program.rs`). It takes no environment from its caller except the one operation label (q72, below). So a git
  shim cannot be given to one call or one test thread. A test that needs one (a kill at the Nth ref update, an old
  git) runs Wuji as a child process with the shim first on `PATH`.
  Removing the two fields makes every test that set them fail to compile, so none keeps passing without its shim.
- **Where ccvcslib's answer differs** from a Returns cell below, ccvcslib's governs and the caller adapts. Known:
  `write_blob_paths` (q63) refuses a path the tree lacks with nothing written; a deletion pushed (q69) names the
  remote's expected id (`At(id)`).
- **The op label.** An op's ref moves and its pushes carry ccvcslib's operation label (q72) `MORTAR_OP=<op id>` on
  q52 and q69, through gitio's `update_refs_labelled` and `push_labelled` (`update_refs` and `push` are the same
  with no label), in place of the env entry oplog's `op_git` adds today. A folder's branch attach (q53) carries no
  label: the guard checks only the origin and integration branches, never HEAD. The guard hook reads the label as
  before. The guard hook's own git calls take no slot, since ccvcslib marks the git it starts
  (`CCVCSLIB_IN_GIT`), so a guarded write cannot deadlock on the cap.
- **The version.** `version()` becomes q71 `system_version`, and its `meets_write_floor` is the floor check. cli
  still checks once per run as SPEC-cli 01 says: before any verb that runs git, and exit 3 under 2.46.0.
- **The two runs outside gitio move in.** folders' `make/attach_head.rs` asks q53 `put_on_branch`, and land's
  `guard/check_hooks_path.rs` reads q47 `hooks_folder` (its `configured`), each through a gitio operation. After this,
  no crate but gitio names ccvcslib, and no production code starts `git`.
- **mr disk's object quarantine goes.** ccvcslib clears an inherited `GIT_OBJECT_DIRECTORY`, so `mr disk`'s joined
  check (q57) writes the folder's blobs into the repository's store, as `mr status`'s check already does. They are
  the blobs a save would write; those no ref reaches, git prunes.
- **The commit hooks move at ccvcslib's next tag** (Bob's answer to W4, 2026-11-29). ccvcslib rebuilds its commit
  with hooks Wuji's way, in place of q74's `On`: a commit made from a tree with chosen parents, touching no working
  folder, with pre-commit and commit-msg run by `git hook run` on a private index holding that tree. Until the pin
  moves to that tag, `Git::commit_hooks` stays as "Commit hooks" below says, with the private runner pieces its
  temporary index needs. Its hooks folder comes from q47. q74 as built at v0.3.0 (`commit_index` with
  `CommitHooks::On`, plain `git commit`) is not used: Wuji's hooked commits are built from a tree with chosen
  parents, outside any working copy for a squash. Their refs move through the op log with the intent written
  first, and a zone or integration folder's other staged entries are kept.
- **`snapshot_tree` stays on gitio's own runs too** (ADR 0004). ccvcslib's q57 at v0.3.0 adds every file, then
  removes the excludes from its temporary index. So an excluded path that the base tracks drops out of
  the tree, and a save would record its deletion (a tracked `node_modules/`, for one; checked on git 2.56). An
  excluded folder git does not ignore is also hashed and written on every snapshot. gitio's way excludes at the
  add (`:!<exclude>`), so excluded paths are never hashed and keep the base's entries. q57 excluding at the add,
  and taking both of snapshot's kinds of exclude (a build-output folder at any depth, and one exact path for a
  file refused for its size), is asked of team-ccvcslib for its next tag. Until the pin moves to that tag,
  `snapshot_tree` keeps its WO-gitio-2 runs and snapshot's excludes as they are.
- **`worktree_list` derives what q38 does not answer** (ADR 0004). q38 gives each working copy's root, revision
  and branch. gitio's `Worktree` keeps its fields:
  - `prunable` is true when the root no longer exists on disk;
  - `bare` is true for the entry that is the shared store itself, with no working copy (q7, q8, q34);
  - `detached` is true when there is no branch.
  The callers skip bare and prunable entries because those folders cannot be used, and these answers serve that.
  `locked` is dropped, since no caller reads it.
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
| index_tree, tree_with_paths | 58 `index_as_tree`, 59 `tree_with_paths` |
| snapshot_tree | none yet (CCV-Q57, above); 57 `files_as_tree` once it excludes at the add |
| set_index, folder_move, write_blob_paths | 61 `set_index`, 62 `move_working_copy`, 63 `write_paths_from` |
| replay, replay_available | 56 `replay_onto`, `can_replay` |
| trailers, with_trailers | 48 `message_trailers`, 60 `message_with_trailers` |
| hooks_path | 47 `hooks_folder` |
| ls_remote, remote_push_urls | 49 `remote_refs`, `remote_push_urls` |
| fetch_ref, push | 68 `fetch_ref`, 69 `push_refs` |
| disk_usage_only, output_chars | 50 `bytes_only_reached_by`, 51 `listing_size` |
| maintenance | 70 `pack_store` |
| version | 71 `system_version` |
| folders' attach_head | 53 `put_on_branch` |
| commit_hooks | none yet (W4, above) |

- **Tests for step 2.** ZUTs of gitio's conversions, on ccvcslib answers built in the test. gitio's ZITs that
  prove git's behaviour go when the operation moves: ccvcslib's own tests (`tests/vcs`) now prove it. The callers'
  tests in folders, snapshot, join, land and cli stay, and prove Wuji works on ccvcslib.

The sections below describe each operation as built before step 2. Their Returns still govern gitio's answers.
Their git commands and runner rules now say how ccvcslib answers, and gitio no longer carries them.

## WO-gitio-1: the runner
- `Git` value: path to the git binary (default `git` on PATH), the repository dir (passed as `-C`), extra env.
- `run(args, opts) -> Output{status, stdout: Vec<u8>, stderr}`; opts: stdin bytes, extra env (e.g. `GIT_INDEX_FILE`),
  cwd override. Never a shell; args as a list.
- Every run: clears inherited `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_NOGLOB_PATHSPECS`, `GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`,
  `GIT_ICASE_PATHSPECS` (WO-gitio-4) unless the caller sets them (Mortar runs inside git hooks, which set them);
  sets `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0` for read commands. This list is gitio's runner
  before step 2. Since step 2, ccvcslib removes inherited git variables by its own list (its section 6) on every
  run, whether or not Mortar's caller set them.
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
| snapshot_tree | temp index: `read-tree <base>`, `add -A -- . ':!<exclude>'...`, `write-tree`, all with `GIT_INDEX_FILE` | tree Oid; the folder's own index untouched |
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

## Commit hooks (Wuji step 1; Orc #5311, #5323; answered #5312)
- `Git::commit_hooks(tree, message) -> Result<CommitHooksOutcome, GitError>`; `CommitHooksOutcome::{Message(String) |
  Refused(HookRefusal{hook, code: Option<i32>, stdout, stderr})}`. `Message` is the message to commit, with any edit
  the commit-msg hook made kept.
- Hooks found by `Git::hooks_path` as git finds them (`core.hooksPath`, else `<git dir>/hooks`); a missing,
  non-regular or non-executable hook is skipped. Started directly (no shell), cwd the work-tree top (bare: the git
  dir), null stdin, `GIT_EDITOR=:`, `GIT_INDEX_FILE` names a temp index holding `tree` as `Git::set_index` sets a worktree's index: read-tree, then
  sparse-checkout reapply when the folder is sparse (`core.sparseCheckout` true); out-of-cone paths absent from disk are
  skip-worktree, so a hook's `git status` shows nothing deleted, as under `git commit`. A bare repository gets the
  read-tree only. The folder's own index and working files are never written (#5364). The message in a temp file.
  pre-commit first; its refusal skips commit-msg. Temp files removed on every return. No skip flag.
- A hook is not a git run: it gets `GIT_TERMINAL_PROMPT=0` and the hook-variable scrub of "Every run", but keeps the
  user's locale (no `LC_ALL=C`) and no `GIT_OPTIONAL_LOCKS`, since its output is for a person.
- Callers: mr save (and the save mr join makes of unsaved work first; refused: no commit, no branch move, no save op, the index as it was; the safety snapshot taken before it stands, nothing joined), mr commit-files (zone and integration folders) and land squash run it before their commit; on
  `Refused` (save: no commit, no branch move, no save op, the index as it was; the safety snapshot taken before it stands; the others move nothing) (cli exit 3, the hook's stdout and stderr shown). mr snapshot, replays, resolved commits, partner merges,
  landing merges and remake_orphans run no hooks (snapshot is the end-of-turn safety copy; the rest carry no new
  content, as git rebase and merge).
- ZIT: a refusing pre-commit and a refusing commit-msg, each with nothing committed; a commit-msg edit kept.

## Tests
- ZUT (coders, test-writer): argument building and every parser, on captured git output bytes. No git process in a ZUT.
- ZIT (gitio's test-writer, real git on throwaway repos; S-135): each operation against a throwaway repo made by a test helper (`TestRepo`: tempdir,
  `git init`, removed on drop). Include: merge_tree conflict lists; `merge=union` honoured only with --attr-source;
  update_refs refusing on a stale expected value with nothing moved; snapshot_tree leaving the folder index byte-equal.

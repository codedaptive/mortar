# SPEC gitio (Designer-Mortar, 2026-11-13)

Governed by: MISSION-mortar-2026-11-11.md (Layout; Fixed inputs; "runs git as a program, links no git library"),
6-TO-FORGE-branch-flow-v5.5.md §2 (the git way for each operation). gitio is the only crate that starts `git`.
Depends on nothing outside std (a crate for temp dirs is allowed in dev-dependencies only).

## WO-gitio-1: the runner
- `Git` value: path to the git binary (default `git` on PATH), the repository dir (passed as `-C`), extra env.
- `run(args, opts) -> Output{status, stdout: Vec<u8>, stderr}`; opts: stdin bytes, extra env (e.g. `GIT_INDEX_FILE`),
  cwd override. Never a shell; args as a list.
- Every run: clears inherited `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_PREFIX`, `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES`, `GIT_NOGLOB_PATHSPECS`, `GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`,
  `GIT_ICASE_PATHSPECS` (WO-gitio-4) unless the caller sets them (Mortar runs inside git hooks, which set them);
  sets `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0`, `GIT_OPTIONAL_LOCKS=0` for read commands.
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

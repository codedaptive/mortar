# Orders below land that SPEC-land needs

## WO-gitio-13 (rules as SPEC-gitio: wrapper + pure parser; Returns governs)
| Operation | git | Returns |
|---|---|---|
| push | `push --porcelain [--force-with-lease=<ref>:<expected>] <remote> <src>:<dst>...` (delete: `:<dst>`) | per ref: Pushed, UpToDate, or Refused (stale lease / not fast-forward / hook), nothing guessed from prose |
| fetch_ref | `fetch --no-tags <remote> +<src>:<dst>` | ok |
| ls_remote | `ls-remote <remote> <ref patterns>` | Vec<(Oid, refname)> |
| hooks_path | `rev-parse --path-format=absolute --git-path hooks` | the store's hooks dir, core.hooksPath honoured |
| first_parent_list | `rev-list --reverse --first-parent <base>..<tip>` | Vec<Oid>, oldest first |
| is_ancestor | `merge-base --is-ancestor <a> <b>` (exit 1 = no, an answer) | bool |

## WO-oplog-9
- apply and apply_protected run their update_refs with `MORTAR_OP=<op_id>` in the run's env, and offer the same
  env to a caller's push inside an open intent (publish, backup), so the guard's hooks can match the move (S-60).
- `open_intent(op_id)` exported for the hook: the intent's moves, or none.

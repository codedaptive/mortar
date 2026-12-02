# WO-cli-5: folder and upkeep verbs (for the harness: codeteam, Forge; `--actor` required, except `ccwuji log`, S-114)

| Verb | Calls | Notes |
|---|---|---|
| `ccwuji folder zone <zone> <path> [--start <commit>]` | folders make_zone_folder | paths from config zones + root_files; a zone whose branch does not exist yet starts at the origin branch's tip when `--start` is not given (`--start` overrides; an existing branch ignores both; no origin branch either: refused, naming `--start`) (S-149) |
| `ccwuji folder request <zone> <request> <path> --paths <p>...` | folders make_request_folder, then folders clone_build_dirs from the zone folder | the work-order paths; the zone folder's build dirs cloned (SPEC-folders WO-folders-3, S-223) |
| `ccwuji folder request <zone> <request> <path> --paths <p>... [--with <zone>]...` (M9 G6; S-228, S-231, S-233) | join make_partner_merge(zone tip, partner tips in the order given), then folders make_request_folder_on with the merge as base and the partners recorded, then clone_build_dirs | a partner already in the zone is dropped and named (JSON `partners_in_zone`); with none left it is a plain cut. A conflicting merge is refused (exit 3), naming the partner and files, nothing made. `--with` naming the zone itself, or one partner twice, is a usage error (exit 2); an unknown partner is unknown_zone_report (exit 3); a missing partner branch is ZoneBranchMissing. JSON adds `partners` ({zone, tip} each). The folder verb notes gain one `--with` note |
| `ccwuji folder remove <path>` | snapshot folder_saved_state, folders remove | saved = folder_saved_state's saved and no refused file (S-32, S-84) |
| `ccwuji folder attempts <n> <dir>` | folders make_attempts | in a request folder; attempt k is made at `<dir>/try-<k>`, `<dir>` outside the request folder (relative to it when relative; inside it: exit 2) (S-127) |
| `ccwuji folder keep <k>` | folders remake_orphans, snapshot folder_saved_state, folders keep | in a request folder, one command: remake_orphans first (repeat-safe, touches no files), then folder_saved_state for every attempt, then keep; any unsaved attempt refuses before keep touches anything (S-96 (2), S-98, S-131) |
| `ccwuji folder drop` | folders remake_orphans, snapshot folder_saved_state, folders drop_attempts | in a request folder: every attempt dropped, none kept; the same order as keep: remake_orphans, folder_saved_state, then drop_attempts; any unsaved attempt refuses before drop_attempts touches anything (S-82, S-96 (2), S-127, S-131) |
| `ccwuji snapshot` | snapshot_folder_formatted | in a folder; the end-of-turn and before-gate call (feature list §1). The harness's hook runs it; exit 0 also when nothing changed |
| `ccwuji overlap <zone>` | join overlap | open requests from the folder records (S-45) |
| `ccwuji disk` | folders disk | per folder, store, refs, what a sweep frees (a plain sweep: the refs part); each folder's build bytes with the next step `ccwuji sweep --idle-days <n>` (S-141) |
| `ccwuji sweep [--idle-days <n>] [--ref <full name>]...` | folders sweep_build, sweep_refs | under the `folders` lock; build output is swept only with `--idle-days <n>` (no default); `--ref` carries the caller's extra refs (S-53, S-141) |
| `ccwuji log [--ref r] [--actor a] [--key k]` | oplog history | read only: no lock, no op, no actor of its own; `--ref`, `--actor`, `--key` are optional filters joined by AND, none = the whole log; `--json` lists the op records as oplog encodes them (S-114) |
| `ccwuji stats [--zone <zone>]` (ADR 0031) | folders need_records, oplog history | read only: no lock, no op, no actor of its own. Per zone, then a total line: requests made (each creation of a `refs/heads/req/<zone>/<request>` branch the op log records), needs (each widening `need` recorded, SPEC-folders WO-folders-2), how many of those were gaps, and how many requests needed at least one path; then the paths needed most, up to ten, with their counts; then, only when need_records counted lines it could not read (SPEC-folders WO-folders-2 `unreadable`), the line `unreadable need lines: N`, since those widenings are missing from the counts above. JSON `zones` [{zone, requests, needs, gaps, requests_that_needed}], `total`, `unreadable` (N, always present, 0 when none), `top_paths` [{path, count}] |
| `ccwuji restore <op id> <ref>...` | oplog restore (protected) | one lock from the refs named: one zone's refs (`req/<z>/*`, `zone/<z>`, `refs/wuji/snap/<z>/*`) take `join-<z>`, the landing refs (integration, origin) take `land`; refs of both, of two zones, or an unknown ref, exit 2 (usage, before any lock); a held lock, exit 4. Under the lock, after recover: a folder whose branch is a restored ref and whose work is not saved (S-32), or whose ref the restore would delete, refuses (exit 3, nothing moved, naming the folder; next: have its agent run `ccwuji save`, then repeat). Then moves the folder on that ref, old and new from the op's recorded moves (S-113). A repeat moves a folder only while its ref still holds the op's new value, with the saved check made against the snapshot ref's old value in the done record; a ref moved on since: "the folder <path> stays: its ref has moved on since op <op id>", JSON `folders_left`, exit 0, already-done (S-122) |

- `ccwuji folder refresh <zone folder path>` (M9 G1, S-215, name S-216; refused on a request or attempt folder, next
  `ccwuji join`): for the harness's ZIT on the zone's newest commit between publishes. Under `join-<z>`: the zone
  folder's sparse paths set to the config's current zone paths (as `ccwuji folder zone` computes them), then the
  folder moved to the zone branch's tip by after-publish's move (find the branch value whose tree equals the folder's
  index, then folder_move; S-139, S-140), with after-publish's refusals and next steps for a zone folder. Already at
  the tip with those paths: exit 0, nothing changed.
- An agent's reach is its own folder and zone: these verbs are not among the six and print no `next:` aimed at an
  agent. Who may run them is the harness's rule (feature list §7); Wuji records `--actor` in every op
  (`ccwuji log` writes none).

## Tests
RIT (Nagatha, cli_rit; S-136): each verb once through the binary; `ccwuji snapshot` in a sparse folder; sweep with an
extra ref.

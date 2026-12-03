# SPEC folders (Designer-Mortar, 2026-11-13)

Governed by: mission (priority 3; "every folder is an ordinary git worktree"; Done 5), feature list §1 (`need`,
attempt folders, no state to get stuck in) and §3, SPEC-branch-flow-v5.5 lines 22, 36-37, 47. Depends on gitio
(incl. WO-gitio-3), oplog. Names: S-17. Folder record: S-18.

## WO-folders-1: make a folder
- `make_zone_folder(zone, paths, start: Option<&Oid>)`: a missing `zone/<zone>` is created at `start` through oplog
  apply (old = absent), never by `worktree add -b`, so it is logged and undoable (S-27). Worktree on that branch
  (S-17), `--no-checkout`, then sparse_set
  (cone) to the zone's paths, its in-repo dependencies and the root build files, given by the caller; then checkout.
- **What goes to git's cone** (ADR 0033, Kong krkvqwtt#2): cone mode takes folders only. Each time a cone is set
  or added to (make and its refill, a zone folder's paths set again, need, remake_orphans), each path is handed to
  git this way. A top-level file is left out, since cone mode always checks those out. A nested file is replaced by
  its parent folder. Any other path (a folder, a gitlink, a path absent from the tree) goes as it is. The list keeps
  each folder once, in the order first met. Only what git is given changes: the record's work-order and needed
  paths, and needs.jsonl, keep each path as it was asked. So a needed file's siblings are checked out with it, yet
  save still counts them outside the request's paths (SPEC-cli 02).
- `make_request_folder(zone, request, paths)`: branch `req/<zone>/<request>` at the zone's newest commit, created
  through oplog apply (old = absent); sparse to `paths`. One folder at a time per store (lock `folders`).
- Every folder gets its record (S-18): kind, zone, request, base commit, work-order paths, needed paths, parent, and
  for a request on its partners' merge an optional last key `partners` (WO-folders-7).
- Repeat-safe: an existing folder with the same record gets sparse_set and checkout run again (finishing an
  interrupted fill) and is returned, with no second folder and no refusal (S-26); a different one is a refusal naming it.
  One exception: a same-record folder whose index has unmerged entries (seen through gitio status_paths) was
  already filled, so the repeat skips the refill and returns the record, touching nothing (S-36).
- Refuses when free disk is under the floor (default 10 GB, caller may set), naming what a sweep would free.
  Free disk is the space on the folder's volume that the caller may use, space the system frees on demand
  included. It is always asked of the system itself: no program is run (never `df` or `du`) and no output is read
  (ADR 0035).
  - On macOS it is the volume's available capacity for important usage (Foundation's
    `volumeAvailableCapacityForImportantUsage`, the resource key `NSURLVolumeAvailableCapacityForImportantUsageKey`
    asked of the folder's URL). It counts what macOS frees when asked (purgeable files, local snapshots), which the
    free blocks alone leave out.
  - On Linux, and every other Unix but macOS (the BSDs among them), it is `statvfs`'s blocks available to the
    caller times its fragment size (`f_bavail * f_frsize`), asked through `libc`.
  - On Windows it is GetDiskFreeSpaceExW's bytes free to the caller, asked through the `windows-sys` crate (Windows
    only) (SPEC-platforms, ADR 0025).
  - A call that is `unsafe` sits in one file per platform whose header says why, as dir_fd.rs's calls do. A new
    crate for it is a root dependency (the orchestrator's), used by folders only. A volume the system cannot answer
    for is DiskProbe, naming the path asked and the system's error, as today; never a guess.

## WO-folders-2: need and the gap
- `need(git, folder, path, actor, pids)`: sparse_add of the path as WO-folders-1's cone rule gives it (a nested
  file adds its parent folder), and the path itself added to the record's `needed` list; `actor` is
  who asked, written to the line below, and `pids` is the lock's process probe. `gaps()` = needed minus work-order
  paths. Repeat-safe.
- **Every widening is recorded** (ADR 0031; Bob, creator #7777: "record every 'need' widening and report the
  count"). A `need` that adds a path not already in the record's `needed` list appends one line to
  `<git-common-dir>/wuji/needs.jsonl` under the `folders` lock: `{"time", "zone", "request", "path", "gap":
  true|false, "actor"}`, `time` in unix seconds as the op log's `at`. A work-order path is in the cone already, yet
  needing it still adds it to the list and writes a line with `gap` false. A repeat that adds nothing appends
  nothing, but for the mending in Order below. The file outlives the folder record, so `ccwuji stats` (SPEC-cli 05)
  counts requests that are long gone. `need_records(git) -> Result<NeedLog, FolderError>` reads it, with no lock:
  `NeedLog {records: Vec<NeedRecord>, unreadable: usize}`, the records of every line that parses, in file order,
  and the count of non-blank lines that do not (a torn last line among them); a missing file is an empty log.
  Sweep leaves the file alone.
  - Order (Coord-folders #7841): the record's `needed` list is written first, then the line. A repeat that finds
    the path already needed appends the line only when `needs.jsonl` has none for this zone, request and path. So
    a kill between the two is mended by the repeat, and no widening is counted twice. A request name used again
    later for a new request can be undercounted by that check; a count may be low, never invented.

## WO-folders-3: copy-on-write build output
- On make, on macOS, the parent's build dir (`target/` by default; caller list) is cloned with `clonefile(2)`
  (APFS). Where clonefile is refused (another filesystem), nothing is copied and status says so: never a byte copy.
- On Windows, which has no clonefile, the build dir is copied instead; the missing clone is no refusal
  (PLAN-finish-wuji step 3, ADR 0024). The copy takes the dir's directories and files. A link inside it (a symlink, a
  junction or any other reparse point) is never followed and is left out. The outcome is `Copied` (JSON `copied`). cli
  names it among the dirs not shared, and why: copied, since Windows has no copy-on-write clone, so it takes its full
  size on disk. The checks that come before a clone come first here too, by path as off macOS today: a dir that is not
  a plain relative path, a symlink at the dir in the parent, or a symlinked ancestor on either side is Refused; a
  parent without the dir is Absent; a folder that has it already is Kept. A copy that fails part way removes what it
  made and is Refused with the error, so a repeat copies again rather than keeping half a dir.
- On Linux, as before: every clone is Refused ("clonefile(2) is macOS only; nothing copied").
- Parents (S-223): a request folder's parent is its zone folder; cli clones on `ccwuji folder request`
  (clone_build_dirs). An attempt folder's parent is its request folder; cli does not clone for attempts yet (found
  work after 0.3.0). A zone folder has no parent named, so nothing is cloned for it (on the next review list).

## WO-folders-4: move a folder
- `move_folder(git, folder, old, new, saved, actor)` (S-49): only when the caller passes `saved = true` (the caller
  asks snapshot's `folder_saved_state`; folders does not depend on snapshot, a sibling crate, as S-23); otherwise refused
  with the next step (`ccwuji save`). The caller holds the lock (S-16, S-25).
- gitio folder_move, then the branch: still at `old` -> moved to `new` as one oplog op; already at `new` (join's op
  moved it, S-47) -> no second op; anywhere else -> refused (BranchElsewhere).
- `index_tree: Option<&Oid>`, a seventh argument (S-87), for the move after a resolve, where the resolved files
  differ from an index still at the old tip and git refuses. Some(t): after the checks above, the plain folder_move(old, new)
  first; only when git refuses it, gitio set_index(folder, t), then folder_move(t, new) (S-88: set_index after a
  completed move would put the index back to t under files already at `new`, and git refuses). None: as above. A
  repeat at any point finishes once: an index already at `new` makes the plain move a no-op, and a kill after
  set_index is finished by the plain move or the fallback. A local edit on a path the zone changed is refused both
  times: MoveRefused with the paths, the index at t.
- Used by join's rebase, by resolve and after a publish.

## WO-folders-5: remove, disk, sweeps
- `remove(git, folder, saved, refused, cap, actor)`: only when its branch is contained in its zone (joined);
  worktree_remove, branch deleted, snapshot refs swept, as one op. Never removes a folder holding unsaved work: the
  caller passes snapshot folder_saved_state's `saved` and `refused` and the cap as they are, and remove applies the rule:
  `saved` false or any refused file is NotRemovedUnsaved, naming the files and the cap (S-32).
- `disk()`: per folder (files, build dir), the store (objects counted once), refs by namespace; what a sweep frees.
- `sweep_build(idle_days)`: build dirs of folders untouched that long (newest mtime of any file in the folder, build
  dir included; S-52).
- `sweep_refs(git, actor, extra_refs, protected)`: snapshot refs of closed requests; a joined `req/` branch with no worktree,
  with its snapshot ref (S-52); and `extra_refs`, the full names the caller passes. t3code's checkpoint refs come
  in that way: Wuji knows no t3code prefix and maps no checkpoint to a request; the caller (Forge, which records
  each checkpoint ref against its order) names them (S-53). An extra ref under `refs/heads/`, `refs/wuji/` or
  `refs/remotes/`, is refused; an absent one is skipped. folders holds no protected list: the caller supplies `protected`
  (SPEC-oplog WO-oplog-2) and every deletion goes through oplog's protected apply, which refuses a protected ref (S-54).
  Then gitio maintenance.
- `disk()` reports what a sweep would free as "up to <n>": an upper bound, since gitio's `rev-list --disk-usage`
  overcounts objects shared below the walk's boundary (S-52, S-75).

## WO-folders-6: attempt folders
- Names (S-69, replacing S-17's attempt name, which git cannot hold beside the request branch): attempt branch
  `try/<zone>/<request>/<k>` under refs/heads; attempt snapshots `refs/wuji/trysnap/<zone>/<request>/<k>`.
  The folder record gains kind Attempt with its number.
- `make_attempts(request, n)`: n folders on those branches from the request's tip, under the folders lock, as
  make_request_folder.
- `keep(k)`: the caller holds the lock, has run recover, and passes `saved` for every attempt to be dropped (S-32
  sense). Any dropped attempt unsaved: refused before anything is touched, naming it. Otherwise: the dropped
  worktrees and try-k's are removed (no force), then one op moves the request branch to try-k's tip and deletes
  every try branch; the op key makes a repeat finish a killed run. The caller then moves the request folder
  (move_folder, S-49's "already at new" case).
- `drop_attempts(request, saved)` (S-82), for a set nobody keeps: the same lock, recover and `saved` rule, for
  every attempt. Any unsaved: refused before anything is touched, naming it. Otherwise the attempt worktrees are
  removed (no force), then one op deletes every try branch; the request branch does not move.
- An attempt with a try branch and no folder (S-94): the caller passes it saved only when its trysnap ref exists
  and that ref's tree equals the try tip's tree; otherwise it is refused, naming it, next step: make its folder
  again on its try branch and `ccwuji save` there.
- An orphan attempt folder (its try branch gone; HEAD unborn, so git refuses a no-force remove) (S-95, S-96):
  `remake_orphans(request)`, under the same lock and recover: for each orphan of the request, with T its trysnap
  commit and P T's first parent, R = commit_tree(T's tree, [P]), message `<request>: attempt <k> re-made from its
  snapshot`, carrying P's Wuji-Change-Id, Wuji-Request and Wuji-Zone when P names this request and zone,
  else no trailers (S-98); set_index to that tree; one op re-makes the try branch at R; files untouched. Answers
  the folders re-made; a repeat changes nothing. No trysnap ref or a parentless T: refused, naming the folder;
  next step: copy out anything wanted, remove it by hand. The cli runs it first, then reads folder_saved_state for every
  attempt, then calls keep or drop_attempts. A re-made attempt is ordinary and may be kept. keep and drop_attempts
  refuse an orphan they still meet (OrphanAttempt, naming it), before anything is touched.
- `remove` of a request folder refuses while a try branch or attempt folder of that request remains
  (AttemptsRemain), next step keep or drop_attempts (S-82).
- Dropped attempts' snapshot refs stay until the request closes, so a drop can be recovered; sweep_refs sweeps
  `refs/wuji/trysnap/` of closed requests with the rest.

## WO-folders-7: a request on its partners' merge (M9 G6; S-228, S-231, S-233; added 2026-11-23, Orc #4937)
- Types `RequestPartner {zone, tip}` and `RecordedBase {base, partners}`, field for field join's Partner and
  RequestBase (SPEC-join WO-join-6); FolderRecord itself is unchanged.
- `make_request_folder_on(setup, zone, request, paths, &RecordedBase)`: make_request_folder's lock and checks, with
  the branch, the folder's HEAD and the record's base all at `base.base`. `{zone tip, []}` is make_request_folder,
  answer for answer. Repeat: same base and partners refills, no op; another base is BranchExists; same base, other
  partners (tip, order or count) is DifferentFolder. A record with no partners asked again with `{zone tip, []}`
  refills as a plain make does.
- `read_recorded_base(git_dir) -> Option<RecordedBase>`: None with no record; a record without the key reads as
  empty partners.
- `rewrite_request_base(git, folder, &RecordedBase)`: the caller holds `join-<zone>`; rewrites base and partners
  only, moves no ref; the caller then moves the folder. Refused on a zone or attempt folder or with no record.
  `{zone tip, []}` removes the key (S-233 (2)).
- On disk: `"partners":["<zone>:<40-hex tip>",...]`, after "parent", in the given order, written only when there are
  partners, so a record without them is byte for byte as before. The decoder refuses it on a zone or attempt
  record, an empty array and a malformed item. `need` keeps it.

## Tests
ZUT: record encode/decode, gap computation, path-set choices, the floor and sweep decisions as data.
RIT (Nagatha; S-135): a zone and a request folder on a throwaway repo are ordinary worktrees (`git worktree list`,
`git status` clean); a moved folder over unsaved work is refused; clonefile shares blocks on APFS.

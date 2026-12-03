# WO-cli-2: status, save, need

## ccwuji status   (read only: moves no ref, writes no file)
Prints: zone and request; changed and untracked paths (gitio status_paths; none: "no changed or untracked paths";
git's unmerged paths, which Wuji's flow never leaves, as "unmerged: <paths>" only when present; the word "conflicted"
is kept for the paused join below, S-178); whether everything is saved, meaning kept as a commit: the folder's tree as
snapshot builds it (snapshot folder_saved_state's `tree`) equals the branch tip's tree, not the snapshot ref's
(S-144), with folder_saved_state's `refused`, the files the size cap refused (WO-snapshot-7, S-84); whether the zone
has commits the request has not taken in (the zone tip is not an ancestor of the request tip, so a join would rebase;
the folder record's base is not used, S-107); a paused join and its conflicted files (join paused_join(git_dir) ->
Option<{commit, files}>, WO-join-6, S-21, S-84); a stalled folder move (the request branch ahead of the folder, S-85;
status takes no lock, so a live join between its ref move and its Done record reads as stalled for that moment, and
the next `ccwuji join` waits on the lock and answers already done, S-154); overlaps with other open requests (join
overlap, S-45), each request's base being its fork point from the zone, merge_base(request tip, zone tip), with its
last snapshot as the tip when it has one (S-108); for a set member (a record with partners, M9 G6) the fork is the
record's base instead, so the partners' files are not counted as its own (S-228 (6), narrowed by S-242 to set members:
a plain request keeps merge_base, and every one of its answers is as before); gaps (needed paths outside the work
order). `--json` in a request folder adds `base` (the record's base: the commit the request's own commits stand on),
`partners` ({zone, tip} each, empty for a plain request) and `partner_moved` (a partner zone's tip is not the one
recorded), after `gaps` and before `savings` (S-232). The plain lines are unchanged, and so are attempt folders.
`next:` is chosen in this order: join (stalled folder move; undo when the stalled move is an undo's, S-143), resolve
(paused join), save (unsaved work), "make your change, then ccwuji save" (no work yet: the branch tip is the record's
base and the folder's tree is the tip's, S-145), join (saved, not joined), "wait for the zone's tests" (joined). In an
attempt folder (S-127): status runs once its progress read knows attempts: it reports attempt k's own try branch and
saved state, and its `next:` never names join or resolve (refused there, S-91): save when unsaved, "make your change,
then ccwuji save" when it has no work yet (S-145), otherwise "wait for the harness to keep or drop the attempts". need
stays refused in an attempt folder (exit 3, S-81(c)): keep carries only the attempt's commits, not needed paths.

## ccwuji save "<sentence>"
- First, a pending folder move (a join-rebase's or an undo's) is finished, as join does (S-86, S-143); a refused
  move refuses the save: exit 3, the paths in the way and the next step, nothing committed (the work is in the
  snapshot ref).
- With a formatter configured: snapshot_folder_formatted (the config's formatter and timeout), then
  save_from_snapshot from that snapshot. With none: snapshot save, which takes its own snapshot.
- The sentence is one non-blank line (S-41); otherwise exit 3 with the rule.
- **What may be saved** (ADR 0031; Bob, creator #7777: "save lists exactly what it saved and refuses files outside
  the request's paths and ignored-by-rule files (secrets, build output) unless named"). The paths save would commit
  are those whose entry differs between the snapshot's tree and the tree of the commit the save is built on (HEAD,
  or the HEAD join read for its save). Before any commit, each is checked:
  - **Outside the request's paths:** not at or under one of the folder record's work-order paths or needed paths.
    A root file counts as outside: it is in the folder to build, not the request's to change.
  - **Matched by the save rule** (an added or modified path; a deletion is not checked against it): the
    config's `save_refuse` (01 "Config"). Unset, the default list, in this order: `**/.env`, `**/.env.*`,
    `!**/.env.example`, `!**/.env.sample`, `**/*.pem`, `**/*.key`, `**/*.p12`, `**/*.pfx`,
    `**/*.keystore`, `**/id_rsa`, `**/id_dsa`, `**/id_ecdsa`, `**/id_ed25519`, `**/.netrc`, `**/.npmrc`,
    `**/.pypirc`, `**/credentials.json`, and build output not already left out: `**/*.o`, `**/*.a`, `**/*.so`,
    `**/*.dylib`, `**/*.dll`, `**/*.exe`, `**/*.class`, `**/*.pyc`, `**/__pycache__/**`. Folders snapshot leaves
    out (`target`, `node_modules`, `.build`, the config's `build_dirs`) and paths git ignores are never saved at all.
  - A path that fails either check is saved only when named: `ccwuji save "<sentence>" --path <path>`
    (repeatable; a named folder covers what is under it). A named path outside the request's paths is not recorded
    as needed; `ccwuji need <path>` does that. A `--path` with no value, an empty one or one starting with `-` is a
    usage error, exit 2, before anything runs.
  - Otherwise: exit 3, nothing committed, the branch unmoved, the work kept in the snapshot ref. One line per path
    refused, with why (`outside the request's paths` or `matches <pattern>`); next: `ccwuji need <path>` when the
    request needs it, `ccwuji save "<sentence>" --path <path>` to save it as it is, or take it out of the folder.
    JSON `refused_paths` [{path, why}].
- **What it says it saved:** after the commit line, one line per path in the commit against HEAD, `added <path>`,
  `modified <path>` or `deleted <path>`, in path order; JSON `saved` [{path, change}]. The same list comes back from
  snapshot (SPEC-snapshot WO-snapshot-3), so the answer is the commit, not a second read.
- `ccwuji join` saves by the same rule. A path it refuses refuses the join, exit 3, nothing moved, with the same
  lines and next steps; join has no `--path`, so its next names `ccwuji save "<sentence>" --path <path>`.
- Nothing changed: exit 0, says so. Files the cap refused are listed with the cap, exit 0.
- `next: ccwuji join`.
- The derived op key is the verb and the folder, with no moves (S-84).

Hooks (Wuji step 1): the save commit is made through gitio commit_with_hooks (SPEC-gitio "Commit hooks"), which runs pre-commit and commit-msg first; a refusal is exit 3, no commit, no branch move, no save op, the index as it was; the safety snapshot taken before it stands, the hook's output shown (01 "Output"). Test: one refusing pre-commit, one refusing commit-msg.

## ccwuji need <path>
- oplog recover under `join-<zone>`, then folders need, which takes the folders lock itself; the cli does not
  hold it too (S-84). Prints the path added; when it is outside the work order, a line saying it is recorded as a gap.
- A path that is not in the repository at the folder's commit: exit 3. Told by gitio path_kind(tree, path)
  (WO-gitio-16); need is built with status, as WO-cli-2s (S-90).
- `next:` as status would give.

## Tests
ZUT: the `next:` choice over the state table; rendering both forms.
RIT (Nagatha, cli_rit; S-136): each verb in a request folder made by the landing verbs; status in a folder with a paused join.

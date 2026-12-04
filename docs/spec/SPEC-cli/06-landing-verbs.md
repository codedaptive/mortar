# WO-cli-6: landing verbs (for the landing script; `--actor` required; all under lock `land`; `guard-hook` excepted, see below)

| Verb | Calls | Exit |
|---|---|---|
| `ccwuji squash <zone>` | land squash | 0 with change ID and commit; 1 on conflict |
| `ccwuji squash <zone> --message <text>` | land squash with the caller's message (M9 G2, S-215) | as `ccwuji squash` |
| `ccwuji withdraw <zone>` (M9 G3, S-215, name S-216; JSON `withdrawn`) | land withdraw | 0 withdrawn, naming the commit, or nothing to withdraw; 3 published or landing |
| `ccwuji would-merge <commit or change ID>` | land would_merge | 0 yes; 1 no, files listed |
| `ccwuji would-merge <commit or change ID> [--with <commit or change ID>]...` (M9 G7, SPEC-land 01 would_merge_with) | land would_merge_with: the squash onto integration, then each `--with` in the order given onto the step before | 0 every step merges, one line per step, next `ccwuji land` for each in order; 1 at the first conflicting step, naming the step and its change and listing its files; JSON adds `step {number, commit}` when conflicted. Says no ref moved, never "no commit written": the trial's merge commits are reached by nothing. No tokens-saved line (S-235) |
| `ccwuji rereview <reviewed commit> <new commit>` | land rereview | 0, the diff on stdout |
| `ccwuji commit-files <path>... [--message <text>]` (M9 G8; S-227, S-229, S-237, S-238; JSON commit, ref, moved, paths, and `staged` (the paths) only on S-238's same) | In the integration folder: under `land`, land commit_files_with_commit_hooks (SPEC-land 03). In a zone folder: under `join-<z>`; the folder's place is read from its index against the zone values in the op log (as refresh does); at the tip, a marker `<folder git dir>/wuji-commit-files-pending` (the tip, then the paths) is written, snapshot commit_paths runs onto the tip, and one `commit-files` op moves zone/<z>; the marker goes after the answer. A request or attempt folder: refused, next `ccwuji save`. Default message `commit-files: <paths joined by ", ">`; a blank `--message` is exit 2 | 0 committed, or `same` with nothing moved. 3 refused: a zone folder behind the tip (next `ccwuji folder refresh`); its index holding staged changes, including the caller's own `git add` of a named path (S-237 (3)), unless the marker shows this folder's own stopped run; a moved tip after a stopped run. Integration: NotLanding (next `ccwuji land`), NotLanded, FolderOffTip. Named paths go as the folder has them (S-237 (4)). A `same` after a stopped run whose files were reverted keeps the marker while the index still holds that run's paths, names those paths, and gives the next step `git restore --staged -- <paths>` (the index back to HEAD, the zone tip; files untouched); the repeat after it removes the marker (S-238) |
| `ccwuji land <commit>` | land land_batch_checked with the config's rule (SPEC-land 10; land_batch, M9 G9), then moves the integration folder if one exists. A batch (M9 G9, S-241): each further `ccwuji land` before `ccwuji publish` merges onto the batch's tip (SPEC-land 03); the answer says which member it is (`landed 2 of the batch`; JSON `batch` [change IDs in landing order]), read with land read_landing_batch after the Landed (S-243) | 0 landed; 1 conflict (integration and the batch unchanged; next: back to the zone, then land the batch's next squash); 4 busy (integration neither at origin nor at the batch's tip); 3 refused, zone already in the batch (ZoneInBatch: the zone and the member's change ID; next: publish or back out first); 3 NoRule or EvidenceMissing, with SPEC-land 10's text and next, nothing written; a refused move of the integration folder after the landing: the landing stands, and if another zone appends to the batch meanwhile a repeat of `ccwuji land` cannot finish it, so next says clear the paths in the way (as lines 47-50 say for any refused move), then `ccwuji back-out` (whose own move meets the same paths), then land again each squash that stands; 2 usage or configuration (not a repository, a missing config, a missing or foreign guard.json; CLI-SPEC-codechi v0.2 §4, #5347) |
| `ccwuji back-out` | land back_out_batch (M9 G9; land back_out before the G9 cli order), integration folder moved back. Names every member backed out, in landing order (JSON `backed_out` [change IDs]; `change_id`, the newest member's, kept); next: land again the squashes that stand, in the same order | 0 |
| `ccwuji publish` | land publish_with_push_checked with the config's rule (SPEC-land 10), once for the whole batch: one push, each member's squash ref deleted (M9 G9, SPEC-land 04); next names `ccwuji after-publish` once for each published zone (read with land read_landing_batch before the land call, since publish removes the state; S-243); on OriginMoved the integration folder moves with integration onto the fetched origin, as back-out moves it (S-137) | 0 published; 3 refused, origin moved, nothing published (says: land again); 3 NoRule or EvidenceMissing, with SPEC-land 10's text and next, nothing pushed; 3 OriginUnevidenced: the remote's commit `<found>` was published without the `publish` names listed, the local origin branch kept and nothing backed out, next `ccwuji evidence add <name> <found>` for each name, then `ccwuji publish` again |
| `ccwuji evidence add <name> <commit or change ID> [--detail <text>] [--file <path>]` (ADR 0031) | land record_evidence (SPEC-land 10), under lock `land`. `--file`: the record's file is named by the path's last component and holds its bytes | 0 recorded, or already recorded the same; 3 a different record stands for that name and commit (named), a bad name (BadName), or a detail with a line break (BadDetail); 2 a `--file` that cannot be read, naming the path; 5 git or the op log failed (Git, Oplog); the plain answer names the ref; JSON `ref`, `record` |
| `ccwuji evidence list <commit or change ID>` (ADR 0031) | land evidence_for, and the rule from the config (land missing_evidence) | read only: no lock, no op; 0 on every listing; 3 refused, the word names no commit; 5 git could not read the evidence. One line per record (name, actor, time, detail), then each rule name still missing for that commit, as land or publish would check it. With no `evidence` key the records are followed by NoRule's line, "no evidence rule is set", and its next (SPEC-land 10); with both lists empty, by "no evidence required by this repository's rule"; JSON `records`, `missing` |
| `ccwuji publish --no-push` (M9 G4, S-217; JSON `pushed`, false here, true on a plain publish) | land publish_with_push_checked with push off: the local origin branch only (SPEC-land 04); on OriginMoved the integration folder moves back as on a plain publish | 0 published; 3 refused, local origin moved, nothing published (says: land again); 3 NoRule or EvidenceMissing, as a plain publish |
| `ccwuji after-publish <zone> [--move <zone>]...` | land after_publish, then each named zone's folder brought to its branch tip (S-139) | 0; zones left in place are listed; 3 when a zone folder's move is refused |
| `ccwuji guard install` / `status` | land guard_install / guard_status | 0 (status with no guard.json: not-installed; install over a bad guard.json rewrites it: installed); 3 on a foreign hook, or a relative core.hooksPath (S-176); status: 2 bad-config when guard.json is not a Wuji guard config; status with both evidence lists empty also says "no evidence required by this repository's rule" (SPEC-land 10) |
| `ccwuji guard-hook <name>` | land read_guard_evidence, then guard_decide_with_evidence with the config's rule (SPEC-land 06), input on stdin | 0 allow, silent: nothing on stdout or stderr, also with `--json` (S-111); 3 refuse, printing why, owner and next (git aborts); 2 no-guard-config or bad-config when guard.json is missing or bad (owner: the harness that installs the guard; next `ccwuji guard install`); 2 bad-config when config.json cannot be read, and only for a transaction with a line on the origin branch, since the rule and the evidence are read for those lines alone (SPEC-land 06 allows every other ref); 5 failure with its report |
| `ccwuji bisect <last pass> <failed> --timeout <s> -- <command>...` | land bisect | 0 with the culprit; 3 not found |
| `ccwuji backup` / `restore-backup <host>` | land backup / restore_backup | 0 |

- **Evidence answers** (ADR 0044). Outcome words: `evidence add` recorded, already-recorded, differs, refused;
  `evidence list` listed, refused; land and publish no-evidence-rule, evidence-missing, origin-unevidenced.
  - NoRule: lines `no evidence rule is set`, then `nothing was landed` (or published); owner `whoever sets up Wuji
    in this repository`; next `set one with ccwuji init --require-land <name> --require-publish <name> --replace, or
    --require-none`.
  - EvidenceMissing: line `<commit> lacks the evidence <names>, so nothing was landed and integration was not moved`
    (publish: `nothing was pushed or moved`); owner `whoever proves and reviews <commit>`; next `record each with
    ccwuji evidence add <name> <commit> --actor <name> once it is proven, then <the same verb>` (publish keeps
    `--no-push`); JSON `commit`, `missing` (the names).
  - OriginUnevidenced: lines `<remote>'s <branch> was moved to <found>, published without the evidence <names>` and
    `the local <branch> stays where it was and nothing was backed out, so the landing is still in flight`; owner
    `whoever pushed <found> to <remote>`; next records the names for `<found>` or asks that pusher, then
    `ccwuji publish` again; JSON `found`, `missing`. A publish refusal's JSON ends with `pushed` false.
  - `evidence add`: `recorded <ref>`; `already recorded: <ref> holds the same detail and file; nothing was
    written`; differs: `a different record stands at <ref>; nothing was written`, then the standing record (actor,
    time, detail, file) or why it cannot be read, owner its actor, next `a record is written once and never
    replaced: record under another name, or ask <actor>, who recorded the one that stands`. BadName and BadDetail:
    land's text, next naming the form (lowercase letters, digits and -, 1 to 40; a detail of one line). JSON `ref`,
    and `record` read back after the write (Differs: the standing record; null when none can be shown).
  - `evidence list`: `evidence for <commit>`, one line per record (`<name>: recorded by <actor> at <time>`, then
    `; <detail>` when it has one), one per unreadable record (`<name>: unreadable, so counted as missing: <why>`),
    or `no evidence is recorded for this commit`; then the rule's lines: `missing <name>, which <stage> checks`, each
    `land` name first, then each `publish` name not already listed (a name in both lists once, under land), next
    `record each missing name once it holds: ccwuji evidence add <name> <commit> --actor <name>`; or `nothing
    missing: every name the rule asks for is recorded`. JSON `records`: each readable record (an unreadable one is
    in `missing`, not here); `missing`: `[{name, stage}]`, `[]` with both lists empty, null with no rule.
  - A word that names no commit (`evidence add` or `list`): exit 3, `"<word>" names no commit in this repository;
    nothing was read or recorded`. Usage (exit 2): a missing name or commit, an unknown option, a word after the
    commit, a flag with no value or given twice, an empty `--file`, `--file <path>` naming no file or one that
    cannot be read.
  - help: one landing row, `evidence add|list` (08).
- A change ID is resolved to a commit through `refs/wuji/squash/*` (S-57); `ccwuji land` takes a commit id only,
  so an approval that names a commit lands that commit (S-58). Each `--with` value is resolved as would-merge's own
  squash is; the first refusal is the answer.
- Zone folders and after-publish (S-139, S-140): after land's after_publish answers, for every zone the command
  names whose zone folder exists, whatever land answered for it, the folder moves to the zone branch's tip. It moves
  from <old>: the newest value zone/<z> has held whose tree equals the folder's index tree (gitio index_tree). The
  values are the tip now, then the old and new of every op in the op log that moved refs/heads/zone/<z>. The move is
  gitio folder_move(<old>, tip). There is no saved check: a zone folder has no saved state (S-115). An index already
  at the tip's tree is left as it is. A folder is refused, nothing in it changed and the other zones still done, in
  two cases:
  - No value matches (staged changes, or an index nowhere the branch has been). The refusal says the index matches
    no commit of the zone branch. Its next, in words: take the staged changes out of the folder without resetting its
    index to HEAD alone, then repeat.
  - Unmerged entries, or an unstaged edit or untracked file in the way. The refusal lists the paths. Its next, in
    words: move each one out of the folder or put it back to the folder's index copy, leave the index as it is, then
    repeat.

  A refused folder makes the command exit 3, naming the folder. The repeat is `ccwuji after-publish` with the same
  zones, and it finishes: it finds the folder wherever the branch has stood.
- A stopped integration folder move is finished by the next land, back-out or publish (S-137). Each, under the
  land lock and before its own land call, finds the integration folder; when its index tree equals the tree of the
  old value of the last op that moved the integration branch (the move it missed, read from the op log, as S-116)
  and the branch is now elsewhere, it moves the folder from that old value to the branch tip, then goes on. An
  index anywhere else is not a stall: the verb goes on and the folder is not touched. So a repeat after a kill
  finishes the move, even when land's own answer is the repeat one (NothingToPublish, NothingToBackOut, Landed).
  When that finish is refused (local changes in the way in the integration folder), the verb stops there: exit 3,
  its own land call not made, integration not moved, nothing changed; the refusal names the folder and lists the
  paths in the way. Its next, in words: move each listed path out of the folder or put it back to the folder's
  index copy, leave the index as it is, then repeat the verb (S-137 (3), (4)). Known limit: a clear that resets
  the index to HEAD (already the branch's new commit) leaves no stall for the repeat; the folder's files are then
  its owner's to bring to HEAD, unreported.
- `ccwuji guard-hook` reads config and the oplog only; it takes no lock and moves nothing. Git runs it with git's
  own arguments (SPEC-land 06-guard.md; the hook script execs `ccwuji guard-hook <name>`), so it takes no
  `--actor` and records no op: it acts as git.

- Hooks (Wuji step 1): `ccwuji squash` and `ccwuji commit-files` (zone and integration folders) run pre-commit and
  commit-msg (SPEC-gitio "Commit hooks"); refused: exit 3, nothing moved, the hook's output shown (01 "Output"). One
  refusing-hook test per verb per hook.

## Tests
RIT (Nagatha, cli_rit; S-136): the Done-1 flow end to end through these verbs and the six, on two zones with a bare remote.

# WO-cli-1: the shell

## Arguments
- `ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]`. std only; no argument library.
- Names (PLAN-finish-wuji step 4, ADR 0027): the command is `ccwuji`, one binary with one name. The build makes no
  second name. Every text printed for a person or agent (usage, `next:`, refusals, report lines) names
  `ccwuji <verb>`, and the scripts Wuji writes for git to run call it by the same name (the guard hooks'
  `exec ccwuji guard-hook <name>`). `ccwuji guard install`, when the first `ccwuji` on PATH is not Wuji, says so
  (exit 0, installed): the hooks would run that program. It is Wuji when its canonical path is this binary's, or else
  its bytes contain Wuji's marker, a fixed byte string every Wuji binary carries (NUL,
  `wuji-binary-marker/5e3a9d7c1e4b9a`, NUL; ADR 0028); the candidate is read, never run
  (S-147). No `ccwuji` on PATH: the same, it says no `ccwuji` is on PATH (exit 0, installed). Either way its `next:`
  is to put this binary on PATH as `ccwuji`. A PATH with no git on an absolute entry, an unset or empty PATH
  included, never reaches this check: the git floor refuses first (Folder context; ADR 0016). In a repository Wuji's
  own names are `wuji`: a file (wuji-join.json), a ref (refs/wuji/*), a directory (`<common>/wuji/`), the trailers
  (`Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone`, `Wuji-Squash-Of`) and the hook variable (`WUJI_OP`).
- Names from before the rename (`mr`, `mortar`; ADR 0027): a repository Wuji used under them is moved to the new names
  the first time any verb opens it (SPEC-oplog "The rename's move"). A commit made before the rename keeps its
  `Mortar-*` trailers; every reader of a trailer takes `Mortar-<name>` as the old spelling of `Wuji-<name>`, and a
  message that has both is read by its `Wuji-` one. A path whose attribute is `merge=mortar-regenerate`, written by a
  user in `.gitattributes`, is read as `wuji-regenerate` (SPEC-join). Nothing Wuji adds uses an old name; a replay
  copies a message as it is, old trailers included (SPEC-join WO-join-1).
- Unknown verb or bad arguments: exit 2, with the verbs listed.
- Help: `ccwuji help [<verb>]`, `--help` and `-h` are answered before anything else and change nothing (08-help.md,
  Bob 2026-11-18, S-175).

## Config (S-70)
- `<git-common-dir>/wuji/config.json`, read with oplog's JSON reader, written by `ccwuji init`:
  {origin_branch, integration_branch, remote, zones: {<zone>: {paths: [...]}}, root_files: [...],
   build_dirs: [...], cap_bytes, floor_bytes, formatter: {command: [...], timeout_seconds} | null,
   evidence: {land: [...], publish: [...]}, save_refuse: [<pattern>...]} (the last two: ADR 0031).
- `evidence` is the rule of SPEC-land 10. It has no default: without it land and publish refuse. `ccwuji init`
  writes it from repeatable `--require-land <name>` and `--require-publish <name>`, or both lists empty from
  `--require-none` (refused with either of the others, exit 2). A config written before ADR 0031 has no rule;
  `ccwuji init ... --require-... --replace` adds one.
- `save_refuse` is the save rule of 02 (`ccwuji save`): path patterns, each matched against the whole path from the
  folder's top (Coord-snapshot #7843, #8385; ADR 0034). Each is git's wildmatch with WM_PATHNAME: `*` and `?` never
  cross `/`; a leading `**/` matches zero or more folders, so `**/.env` matches a root `.env`; a trailing `/**`
  matches everything inside; `/**/` matches zero or more folders. So only `**` crosses `/` (a leading `**/`, a
  `/**/` or a trailing `/**`): `*.pem` refuses a top-level `k.pem` but not `src/k.pem`, which `**/*.pem` refuses.
  This is not `.gitignore`'s reading, where a pattern with no `/` matches at any depth. A leading `!` negates. The
  list is read in order and the last pattern that matches decides: a path is refused when that pattern is not
  negated.
  Unset, it is the default list in 02; `--save-refuse <pattern>` (repeatable, in order) replaces that list, and
  `--save-refuse-none` empties it (refused with `--save-refuse`, exit 2, naming both, as `--require-none` is).
- `ccwuji init --origin <branch> --integration <branch> --remote <name> ...`: writes it; repeat with the same
  values changes nothing; different values are refused unless `--replace`. Missing config: every other verb
  refuses with next step `ccwuji init`.
- init's other flags mirror the config keys (S-81): repeatable `--zone <zone>=<path>[,<path>...]`, `--root-file`,
  `--build-dir`, `--formatter <word>`, `--cap-bytes`, `--floor-bytes`, `--formatter-timeout`. An unset value
  takes folders' or snapshot's default.
- A config that cannot be read is refused even with `--replace` (exit 2, bad-config), naming the file; next step: mend or
  remove it by hand (S-81).
- LandRefs and the protected list (the origin branch) are built from it for every call.

## Folder context
- The git floor (S-192, 2026-11-19): once per run, before any verb that runs git, the version is checked against
  gitio's floor (2.46.0); under it, exit 3 naming the git found and the floor; next: install git 2.46 or newer,
  then run `ccwuji <verb>` again. Exempt: help, `--version`, install, uninstall and `ccwuji guard-hook`.
- A git that could not be run is refused by the same check, exit 3. Wuji runs only the first `git` file on an
  absolute entry of PATH (SPEC-gitio), so an unset or empty PATH, or one whose only git is reached through a
  relative or empty entry, has none. gitio gives every such case one answer ("git could not be run"): no git file
  there, one that did not start, or one that did not answer in time. The text says git could not be run, and that
  Wuji runs only the first `git` on an absolute PATH entry: none was there, or it did not start or did not answer
  in time. next: put a working git 2.46 or newer first among PATH's absolute entries, then run `ccwuji <verb>` again
  (ADR 0016, ADR 0017).
- In both floor refusals `ccwuji <verb>` names the command that was run, its subcommand included when the verb has
  them (`folder`, `guard`): `ccwuji guard install`, `ccwuji folder request`. `ccwuji guard` alone is not a step anyone
  can run (ADR 0017). So the floor never meets a `folder` or `guard` with no subcommand, or with a word that is not
  one of its subcommands: that names no verb that runs git, so it is a usage error answered before the floor (exit 2
  with that verb's usage forms), whatever git is on PATH (ADR 0019).
- Agent verbs take no folder, zone or request argument: the folder is the worktree holding the current directory
  (gitio toplevel), its record read through folders (S-18). Not in a Wuji folder: refused, saying so.
- Actor: for agent verbs, `<zone>/<request>` from the record; for other verbs `--actor`, required, except
  `ccwuji guard-hook`: git runs it with git's own arguments, it moves nothing and records no op, so it takes no
  `--actor` (WO-cli-6). `--actor` on an agent verb is exit 2. An agent verb run in a zone folder is refused (exit 3), naming the folder's kind (S-81).
  `ccwuji log` and `ccwuji stats` are also excepted: they only read and record no op, so they take no actor of their
  own (log takes `--actor` as a filter; WO-cli-5). The rename's refs op, run before every verb that reads the
  store, records the actor `ccwuji` whatever the verb (SPEC-oplog, "The rename's move", step 3).
- Every verb that moves a ref: take the lock it needs (`join-<zone>`, `land` or `folders`) through oplog with_lock,
  run recover, then act (S-16). A held lock: exit 4, naming the holder and since when.

## Output
- Plain text: what happened, then where things stand; the last line is always `next: <one step>`.
- `--json`: one object {verb, ok, outcome, next, ...} with full commit ids and change IDs; nothing else on stdout.
- A refusal says why, who owns the thing, and what to do (`next:`), in both forms.
- A commit hook's refusal (gitio's `HookedCommitRefusal`: save, the save `ccwuji join` makes, squash, commit-files) is
  exit 3. The text names the hook, its exit code and what did not move, then gives one `output: <line>` per line the
  hook wrote. `--json` adds `hook` (`pre-commit` or `commit-msg`), `code` (the hook's exit code, or 128 plus the
  signal that killed it: always a number) and `output` (its stdout then its stderr as one text, as gitio gives them).
  The owner is whoever maintains that hook; next: fix what it reports, then run the verb again.
- One exception: `ccwuji guard-hook` allows silently (exit 0, nothing on stdout or stderr, also with `--json`);
  it prints only a refusal or a failure (S-111).

## Exit codes (S-71)
| Code | Meaning |
|---|---|
| 0 | done, or already done (a repeat) |
| 1 | conflict: files listed, `next: ccwuji resolve` |
| 2 | usage or configuration: the command line could not be read, the command ran outside a git repository (not-a-repository), or the config or guard.json it needs is missing (no-config, no-guard-config) or cannot be read (bad-config) |
| 3 | refused: the text says why, who owns it, what to do (a worktree with no folder record is not-a-folder) |
| 4 | busy: a lock is held or a landing is in flight; repeat later |
| 5 | failure: git or the disk failed; nothing half-done is left, repeat is safe |

## Operation key
- `--key` is passed to oplog as the op key. Without it the cli derives one from the verb, the folder and the
  values it is about to move (ref, old, new), so a plain repeat of the same command is the same operation.
  Its form is `<verb>-<16 hex of FNV-1a 64>` over those values (S-81).
- save is the exception (S-90): its key (given or derived) names the lock holder and is reported, and is not passed
  to oplog. oplog finds a repeat by key alone, so a key per folder would make every later save answer already-done
  with its work unsaved; save is repeat-safe by S-34/S-41 (a folder equal to HEAD writes nothing).
- The landing verbs (06: squash, land, back-out, publish, after-publish, bisect, backup, restore-backup) and
  `ccwuji guard install` are exceptions too, as save is (S-132): land's calls take no key and draw their own op
  id, so the key names the lock holder and is reported only. Repeat safety is land's own, never the key: squash
  Same, land Landed, back-out NothingToBackOut, publish by its push intent (S-103), after-publish Current for a
  zone already on origin, guard install by its installed check. The read-only verbs (would-merge, rereview,
  guard status, guard-hook) write no op.

## The tokens-saved record (Wuji step 4 rule, pulled forward; Bob #5568, Orc #5577, WO-cli-savings-session)
- A verb that replaces git output an agent would otherwise read appends one line to `savings.jsonl`, counted against
  that git output (the baseline is what the agent would read without Wuji).
- Where (ADR 0028): `savings.jsonl` is in `$XDG_STATE_HOME/ccwuji/`, and the record's user config is
  `$XDG_CONFIG_HOME/ccwuji/config.json`. An XDG variable that is unset, empty or not an absolute path is ignored, as
  the XDG Base Directory spec says, and `$HOME/.local/state/ccwuji/` and `$HOME/.config/ccwuji/` are used. `$HOME`
  here is the home folder of SPEC-platforms: `USERPROFILE` on Windows (ADR 0030). The files the record kept under
  `mortar/` before the rename are neither read nor moved.
- Each line carries `session`, the value of `CODETEAM_SESSION`. With `CODETEAM_SESSION` unset or empty, no line is
  written. codeteam-jj's deck totals only lines whose `session` matches.
- Gortex's per-file caps (each file once per session, at most 8 per call) do not apply: the count has no files.
- The line an answer opens with (ADR 0031) gives the number only: `[ccwuji] tokens saved ≈ <N> (<P>%), estimate`.
  It never asks or tells the agent to say, sum or report anything; what an agent says in its reply is its harness's
  business. The baseline and the output count stay in `--json`'s `savings` object and in `ccwuji help <verb>`
  ("tokens saved is counted against: ..."). The switch stays: `{"savings_line": false}` in the user config file
  above turns the line off; `--json` keeps `savings`.

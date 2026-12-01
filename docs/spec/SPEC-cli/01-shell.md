# WO-cli-1: the shell

## Arguments
- `mr <verb> [args] [--json] [--key <operation key>] [--actor <name>]`. std only; no argument library.
- Names (S-133, Bob #2140): the command is `mr`; one binary answers to `mr` and `mortar` alike (argv[0] changes
  nothing). Every text printed for a person or agent (usage, `next:`, refusals, report lines) names `mr <verb>`.
  Scripts Mortar writes for git to run keep `mortar` (the guard hooks' `exec mortar guard-hook <name>`): Homebrew's
  `mr` (myrepos) can come first on PATH, and a hook that ran it would bypass the guard. The build makes both
  names (a second `[[bin]]` or an equivalent, the lane's choice; WO-mr-rename). `mr guard install`, when the first
  `mr` on PATH is not Mortar, says so and names `mortar` as the way in (exit 0, installed). It is Mortar when its
  canonical path is this binary's, or else its bytes contain Mortar's marker, a fixed byte string every Mortar binary
  carries; the candidate is read, never run (S-147). No `mr` on PATH: the same, it says no `mr` is on PATH and
  names `mortar` as the way in (exit 0, installed), since every printed `next:` names `mr`. A PATH with no git on an
  absolute entry, an unset or empty PATH included, never reaches this check: the git floor refuses first (Folder
  context; ADR 0016). `mortar` stays where it names the product, a file (mortar-join.json), a ref (refs/mortar/*) or a directory
  (`<common>/mortar/`).
- Unknown verb or bad arguments: exit 2, with the verbs listed.
- Help: `mr help [<verb>]`, `--help` and `-h` are answered before anything else and change nothing (08-help.md,
  Bob 2026-11-18, S-175).

## Config (S-70)
- `<git-common-dir>/mortar/config.json`, read with oplog's JSON reader, written by `mr init`:
  {origin_branch, integration_branch, remote, zones: {<zone>: {paths: [...]}}, root_files: [...],
   build_dirs: [...], cap_bytes, floor_bytes, formatter: {command: [...], timeout_seconds} | null}.
- `mr init --origin <branch> --integration <branch> --remote <name> ...`: writes it; repeat with the same
  values changes nothing; different values are refused unless `--replace`. Missing config: every other verb
  refuses with next step `mr init`.
- init's other flags mirror the config keys (S-81): repeatable `--zone <zone>=<path>[,<path>...]`, `--root-file`,
  `--build-dir`, `--formatter <word>`, `--cap-bytes`, `--floor-bytes`, `--formatter-timeout`. An unset value
  takes folders' or snapshot's default.
- A config that cannot be read is refused even with `--replace` (exit 2, bad-config), naming the file; next step: mend or
  remove it by hand (S-81).
- LandRefs and the protected list (the origin branch) are built from it for every call.

## Folder context
- The git floor (S-192, 2026-11-19): once per run, before any verb that runs git, the version is checked against
  gitio's floor (2.46.0); under it, exit 3 naming the git found and the floor; next: install git 2.46 or newer,
  then run `mr <verb>` again. Exempt: help, `--version`, install, uninstall and `mortar guard-hook`.
- A git that could not be run is refused by the same check, exit 3. Mortar runs only the first `git` file on an
  absolute entry of PATH (SPEC-gitio), so an unset or empty PATH, or one whose only git is reached through a
  relative or empty entry, has none. gitio gives every such case one answer ("git could not be run"): no git file
  there, one that did not start, or one that did not answer in time. The text says git could not be run, and that
  Mortar runs only the first `git` on an absolute PATH entry: none was there, or it did not start or did not answer
  in time. next: put a working git 2.46 or newer first among PATH's absolute entries, then run `mr <verb>` again
  (ADR 0016, ADR 0017).
- In both floor refusals `mr <verb>` names the command that was run, its subcommand included when the verb has
  them (`folder`, `guard`): `mr guard install`, `mr folder request`. `mr guard` alone is not a step anyone can run
  (ADR 0017). So the floor never meets a `folder` or `guard` with no subcommand, or with a word that is not one of
  its subcommands: that names no verb that runs git, so it is a usage error answered before the floor (exit 2 with
  that verb's usage forms), whatever git is on PATH (ADR 0019).
- Agent verbs take no folder, zone or request argument: the folder is the worktree holding the current directory
  (gitio toplevel), its record read through folders (S-18). Not in a Mortar folder: refused, saying so.
- Actor: for agent verbs, `<zone>/<request>` from the record; for other verbs `--actor`, required, except
  `mortar guard-hook`: git runs it with git's own arguments, it moves nothing and records no op, so it takes no
  `--actor` (WO-cli-6). `--actor` on an agent verb is exit 2. An agent verb run in a zone folder is refused (exit 3), naming the folder's kind (S-81).
- Every verb that moves a ref: take the lock it needs (`join-<zone>`, `land` or `folders`) through oplog with_lock,
  run recover, then act (S-16). A held lock: exit 4, naming the holder and since when.

## Output
- Plain text: what happened, then where things stand; the last line is always `next: <one step>`.
- `--json`: one object {verb, ok, outcome, next, ...} with full commit ids and change IDs; nothing else on stdout.
- A refusal says why, who owns the thing, and what to do (`next:`), in both forms.
- A commit hook's refusal (gitio's `HookedCommitRefusal`: save, the save `mr join` makes, squash, commit-files) is
  exit 3. The text names the hook, its exit code and what did not move, then gives one `output: <line>` per line the
  hook wrote. `--json` adds `hook` (`pre-commit` or `commit-msg`), `code` (the hook's exit code, or 128 plus the
  signal that killed it: always a number) and `output` (its stdout then its stderr as one text, as gitio gives them).
  The owner is whoever maintains that hook; next: fix what it reports, then run the verb again.
- One exception: `mortar guard-hook` allows silently (exit 0, nothing on stdout or stderr, also with `--json`);
  it prints only a refusal or a failure (S-111).

## Exit codes (S-71)
| Code | Meaning |
|---|---|
| 0 | done, or already done (a repeat) |
| 1 | conflict: files listed, `next: mr resolve` |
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
  `mr guard install` are exceptions too, as save is (S-132): land's calls take no key and draw their own op
  id, so the key names the lock holder and is reported only. Repeat safety is land's own, never the key: squash
  Same, land Landed, back-out NothingToBackOut, publish by its push intent (S-103), after-publish Current for a
  zone already on origin, guard install by its installed check. The read-only verbs (would-merge, rereview,
  guard status, guard-hook) write no op.

## The tokens-saved record (Wuji step 4 rule, pulled forward; Bob #5568, Orc #5577, WO-cli-savings-session)
- A verb that replaces git output an agent would otherwise read appends one line to `savings.jsonl`, counted against
  that git output (the baseline is what the agent would read without Mortar).
- Each line carries `session`, the value of `CODETEAM_SESSION`. With `CODETEAM_SESSION` unset or empty, no line is
  written. codeteam-jj's deck totals only lines whose `session` matches.
- Gortex's per-file caps (each file once per session, at most 8 per call) do not apply: the count has no files.

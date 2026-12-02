# Changelog

What each version of Code Chi Wuji does, for the people and agents who use it. Versions are the workspace's version in `Cargo.toml`, and each release is the tag `v<version>` on `main`.

Versions up to 0.3.0 shipped before the project took the Code Chi Wuji name, with the program under an earlier name. The entries below are written with today's command, `ccwuji`; the verbs, flags, output and exit codes are as each version had them.

## 0.4.0

**The program is `ccwuji`, and a repository moves to Wuji's names on its own.**

- **One program, `ccwuji`.** The earlier `mr` and `mortar` programs, the short-name link and `--short-name` are gone. `ccwuji --version` prints `ccwuji <version> <commit>`. `ccwuji install` places `ccwuji` only and leaves an earlier install alone.
- **Wuji's names in the repository.** State lives in `<git common dir>/wuji/`, a folder's record and a paused join in `wuji-folder.json` and `wuji-join.json`, the hidden refs under `refs/wuji/` and backups under `refs/wuji-backup/`. New commits carry `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone` and `Wuji-Squash-Of`.
- **No step by hand for a repository used by 0.3.0.** The first `ccwuji` command that opens it moves the state folder and its files, rewrites the guard hooks Wuji wrote, then moves the refs, in that order; a kill part way is finished by the next command. Commits made before keep their `Mortar-` trailers and are read as the same; a `merge=mortar-regenerate` attribute is read as `merge=wuji-regenerate`. With both an old and a new state folder present, the command refuses and changes nothing.
- **New exit codes.** 0 done (or already done), 1 conflict, 2 usage or configuration (a command line that cannot be read, a command run outside a git repository, or a config that is missing or cannot be read), 3 refused, 4 busy, 5 failure. Up to 0.3.0 a refusal exited 1, a conflict 2, busy 3 and a usage error 4: a script that reads the exit code needs the new numbers. `ccwuji help` lists them.

## 0.3.0 — 2026-11-23

**Landing gains a message, a withdraw and a local-only publish; request folders share build output.**

### Landing

- **`ccwuji squash <zone> --message <text>`** puts your text first in the squash's commit message, before the list of requests and Wuji's trailers, and Wuji still reads the squash back. A re-squash with a message keeps the squash's change ID; the same message again is already squashed. An empty or blank message is a usage error and writes nothing. Without `--message` the squash is made as before.
- **`ccwuji withdraw <zone>`** takes back a zone's squash before it lands: it deletes the squash ref and names the commit and change ID it withdrew (`--json`: `withdrawn`). A repeat has nothing to withdraw and exits 0. A squash already in the origin branch is refused, as is the landing in flight, whose step is `ccwuji back-out` first. The next squash draws a new change ID.
- **`ccwuji publish --no-push`** moves only the local origin branch to integration and removes the squash ref: no push, and nothing is fetched. If the local origin moved meanwhile, the landing is put back onto it to land again. While an earlier publish's push is still open, `--no-push` is refused and a plain `ccwuji publish` finishes it. `--json` on either form carries `pushed`, true only when this publish's push was confirmed.

### Folders

- **A new request folder gets its zone folder's build output as copy-on-write clones** (clonefile(2), never a byte copy): each configured build dir in the zone folder is cloned into the request folder, with the same files. The answer names each build dir not shared and why: the zone folder has none, the request folder already has it (a repeat, which keeps the request's own changes), or the clone was refused, as for a build dir that is a symlink or sits under one, or when no zone folder of the zone is found. A dir not shared never fails `ccwuji folder request`. `--json` adds `build_output`, one `{dir, outcome, why}` per build dir. Zone and attempt folders are made as before.
- **`ccwuji folder refresh <zone folder path>`** sets a zone folder's paths to the zone's paths in the config and brings the folder to the zone branch's tip, so a zone's tests can run between publishes. A repeat changes nothing. It refuses a request or attempt folder (step: `ccwuji join`), an edit that the move would overwrite (the edit is kept), and a zone the config no longer names (step: `ccwuji init --replace`).

## 0.2.0 — 2026-11-21

**Clearer answers: a re-review that says when the patch is the same, a disk report that says which folders hold work, and refusals that name the fix.**

### Landing

- **`ccwuji rereview` says when the patch is the same.** When the new squash carries the same patch as the reviewed one (the same tree and parents, or equal patch IDs against their first parents), the outcome is `same-patch` and `--json` carries `"same_patch": true`. Its next step leaves it to the caller to decide whether the review still holds on the new base. A squash whose patch changed is answered with only what changed, outcome `rereviewed`, `same_patch` false.

### Upkeep

- **`ccwuji disk` says which folders hold work.** Under each folder's size it shows the folder's unsaved tracked and untracked files, and whether its request has joined its zone: yes, no, or unknown with the reason. `--json` adds `holds`, one entry per folder with `tracked`, `untracked`, `joined` (true, false or null) and `no_joined_answer`. A folder whose joined answer cannot be read is shown as unknown and does not stop the report, and `ccwuji disk` still removes nothing.

### Refusals

- **`ccwuji join` refuses a folder whose HEAD is detached, or whose branch has no commit yet, with the step that fixes it** (exit 1), and so do `ccwuji resolve` and `ccwuji need` for a branch with no commit yet. They used to fail (exit 5) and ask for a repeat that could not succeed. In an attempt folder whose branch has no commit yet, `ccwuji status` names the attempt's branch as its step.
- `ccwuji status` and `ccwuji need` give a failed read of a request's branch in Wuji's own words.

### Fixes

- **`ccwuji save` with a formatter snapshots the folder once,** as `ccwuji join` does. An edit made outside Wuji between the formatter's snapshot and the save is no longer folded into the save.
- **`ccwuji guard install` writes its hooks and `guard.json` through a temporary file it creates fresh** under a drawn name, so a link planted, or a file left by a crash, at a temporary name is never written through or reused.

## 0.1.0 — 2026-11-20

**The first public version.** Wuji writes version-control history for teams of coding agents with plain git: it runs `git` as a program, keeps no store of its own, and every folder it makes is an ordinary git worktree.

### The agent verbs

- **Six verbs for an agent:** `ccwuji status`, `ccwuji save "<sentence>"`, `ccwuji join`, `ccwuji resolve`, `ccwuji need <path>` and `ccwuji undo`. They take no folder or name argument: the folder says who is asking.
- **No staging and no branch names.** `ccwuji save` keeps the folder's work as one commit with the sentence as its subject.
- **Unsaved work is never a refusal.** `ccwuji join` saves it first.
- **A join that meets a moved zone rebases** the request onto it and stops, so the tests can run again before the next `ccwuji join`.
- **Conflicts are resolved in the folder.** A conflicted join lists the files and moves no branch beyond the save of any unsaved work. `ccwuji resolve` writes them into the folder with markers, and finishes the rebase once they are fixed.
- **Undo for an agent's own steps:** its last save, or the last rebase or resolve step of a join. The folder as it stood is kept in a snapshot first. A join that has already moved the zone is not the agent's to undo.

### Folders

- **A folder per zone and per request,** each a sparse git worktree holding only its own paths and the files at the top of the repository.
- **`ccwuji need <path>`** adds a path to a request's folder and records a path outside the request's own as a gap.
- **Attempt folders:** several tries at one request side by side, then keep one or drop them all.
- **A free-disk floor.** Wuji refuses to make a folder when free disk is under the floor (10 GB unless set).

### Saving

- **Change IDs.** A request keeps one change ID across its saves, and a zone's squash keeps one across re-squashes, carried in commit trailers.
- **A size cap for new files** (5 MiB unless set). A new file over the cap is left out and listed, not refused.
- **An optional formatter** runs over the changed files at each save, join and snapshot, under a timeout. A formatter that fails or runs too long is reported and the save goes ahead.
- **Snapshots:** `ccwuji snapshot` keeps a folder's state on a hidden ref without a commit on its branch. Build output (`target`, `node_modules`, `.build`, and any folder named with `--build-dir`) is left out.

### Landing

- **`ccwuji squash <zone>`** makes a zone's joined work one commit on the current origin.
- **`ccwuji would-merge`** says whether a squash would merge into integration, without merging.
- **`ccwuji rereview`** shows only what changed between a reviewed squash and a new one.
- **`ccwuji land`, `ccwuji back-out`, `ccwuji publish`:** one landing at a time. Integration moves to the squash, or to a merge of it; a failed test puts integration back; a pass pushes it to the remote and moves the local origin. A remote that someone else moved meanwhile is fetched and the landing is put back onto it to land again.
- **`ccwuji after-publish`** brings the other zones, and their folders, onto the new origin.
- **The origin branch only moves forward,** and a reviewed squash commit is never rewritten.

### The guard

- **`ccwuji guard install`** adds two git hooks that refuse any move of the origin and integration branches, and any push of them to the configured remote, that Wuji did not make.
- It never overwrites a hook it did not write, and it fails closed when it cannot read its input or its config.

### The operation log, locks and recovery

- **Every move of a branch, a snapshot ref or a squash ref goes through an operation log** that records who asked and why, the old value and the new. `ccwuji log` lists it; `ccwuji restore` sets refs back as of an operation. The copies a fetch leaves under Wuji's own hidden refs are not in it.
- **Every such move names the value it expects to replace,** so two movers cannot overwrite each other.
- **Locks:** one per zone for joins, one for landing, one for folder work. A lock whose holder on the same machine has died is taken over.
- **A killed run is settled by the next one.** Repeating the command finishes the work once.

### Upkeep

- **`ccwuji overlap <zone>`** names the open requests that change the same paths, before anyone joins.
- **`ccwuji disk`** reports what each folder, the object store and the refs cost; **`ccwuji sweep`** deletes the refs finished work leaves behind and, with `--idle-days`, clears the build output of idle folders.
- **`ccwuji backup` and `ccwuji restore-backup`** mirror a machine's in-flight branches, snapshots and squashes to the remote and bring them back.
- **`ccwuji bisect`** names the landing that broke a test, running the caller's command at each step in a throwaway worktree.

### Output

- **Every verb ends with `next:`,** the one step to take (except `--version`, and the guard hook when it allows a move). A refusal says why, who owns the thing in the way, and what to do.
- **`--json`** on any verb gives one JSON object with the outcome, the exit code and the next step (`--version --json` prints its own object, and `ccwuji --json guard-hook` prints nothing when it allows a move).
- **Fixed exit codes:** 0 done, 1 refused, 2 conflict, 3 busy, 4 usage, 5 failure.

### Install and help

- **`ccwuji install`** places the program in `~/.local/bin` and offers a skill file for Claude Code, Codex and Cursor. **`ccwuji uninstall`** removes exactly what install placed.
- **`ccwuji --version`** prints the version and the commit.
- **`ccwuji help`** lists every verb; `ccwuji help <verb>` and `ccwuji <verb> --help` show one verb's usage.

### Known limits

- Unix only. Wuji is built from source; there are no packaged releases.
- Needs `git` 2.46 or newer: the guard reads symbolic-ref writes from git's reference-transaction hook, which older git does not pass to it.
- Licensed under the MIT License; see [`LICENSE`](LICENSE).
- The guard stops accidental moves of the protected branches. It is not a defence against someone who can write to the repository's git folder. See [`SECURITY.md`](SECURITY.md).
- `ccwuji disk` and `ccwuji sweep --idle-days` measure and clear the folder named `target` only, whatever `--build-dir` names.
- A relative `core.hooksPath` is read from the top of each worktree, so the guard does not cover a worktree whose path leads to a folder without the hooks.

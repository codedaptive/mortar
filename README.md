<img src="docs/assets/wuji-hero.png" alt="Code Chi Wuji: many agents, one clean git history." width="100%">

<div align="center">

# Code Chi Wuji

### Version control built for teams of AI coding agents. Plain git underneath.

[Install](#install) · [Quick start](#quick-start) · [git and ccwuji side by side](#git-and-ccwuji-side-by-side) ·
[Features](#features-in-depth) · [Commands](#commands) · [Documentation](#documentation) ·
[Contributing](#contributing)

</div>

Put several coding agents in one git repository and they collide. One commits on top of another's half-finished
edit. One rebases a branch a second agent is still working on. A merge stops halfway and leaves a tree nobody
understands. Someone pushes to the branch that was supposed to hold only proven code, and work is lost. Git has
every tool needed to keep agents apart, and every one of them is easy for an agent to get wrong.

Code Chi Wuji (`ccwuji`) is version control with those mistakes taken out. Each agent gets its own folder and its
own **request**: one piece of work. Finished requests are joined into their **zone**, the part of the repository
one group of agents owns. A zone's work becomes one change that can be reviewed, and that change lands on the main
branch one landing at a time, behind a guard that keeps the main branch clean. An agent needs six verbs and never
types a git write command.

**It works with your tools right now.** The repository stays ordinary git. Every folder Wuji makes is a git
worktree, every save is a git commit, and every git tool, forge and CI system keeps working. Wuji runs `git` as a
program and keeps no store of its own: a person can read everything it writes with plain git.

[![release](https://img.shields.io/github/v/tag/codedaptive/wuji?label=release&color=success)](https://github.com/codedaptive/wuji/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20·%20Linux%20·%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

## Where the ideas come from

Wuji is a Rust program, and most of its ideas are borrowed:

- **[Jujutsu (jj)](https://github.com/jj-vcs/jj):** the operation log with undo and restore, change IDs that
  survive a rewrite, and work that is rebased for you when what it sits on moves.
- **Git worktrees and sparse checkout:** one small folder per task, holding only the files that task needs,
  all sharing one object store.
- **Merge queues:** one reviewed change lands at a time, is tested where it landed, and is published only when the
  tests pass.

## What it adds for agents

Each of these removes something that goes wrong when agents share a repository.

- **A folder per request, holding only what the request needs.** No agent ever works in another's tree, so nobody's
  half-finished edit ends up in somebody else's commit, and an agent reads only the files its work needs.
- **Saving that cannot go wrong.** `ccwuji save "<sentence>"` keeps the work as a commit. There is no staging area
  and no branch name to get wrong, and unsaved work never blocks another command: `ccwuji join` saves it first.
- **Conflicts written into the folder, not left in git's state.** A join that conflicts moves no branch and leaves
  the folder as it was. `ccwuji resolve` writes the conflicted files with markers; the agent fixes them and runs it
  again. There is never a half-done rebase to recover from.
- **One reviewed change per zone, checked before anything moves.** `ccwuji squash` makes a zone's joined work one
  commit. `ccwuji would-merge` says whether it would merge, without merging. `ccwuji land` and `ccwuji publish`
  then move it to the main branch, one landing at a time.
- **An operation log, with undo and restore.** Every branch Wuji moves is written down first: who asked, why, the
  old value and the new. An agent takes back its own last step with `ccwuji undo`; an operator sets any ref back
  with `ccwuji restore`.
- **Commands that are safe to repeat.** An agent that times out and tries again never does a thing twice: a repeat
  of a finished command answers "already done", and a run that was killed halfway is settled by the next one.
- **A guard on the branches that matter.** After `ccwuji guard install`, git itself refuses any move of the main
  and integration branches that did not come from a landing, with a message that says what to do instead.
- **Answers sized for a reader that pays per token.** Every answer ends with `next:`, the one step to take. An
  answer that replaces reading git output says how many tokens it saved.

## Getting started

### Install

Wuji is built from source. It needs a Rust toolchain with Cargo, and `git` 2.46 or newer on the path.

```bash
git clone https://github.com/codedaptive/wuji.git
cd wuji
cargo build --release --locked -p cli
./target/release/ccwuji install
```

`ccwuji install` copies the program to `~/.local/bin` without root. It then offers to add a Wuji skill file to the
agent harnesses it finds (Claude Code, Codex, Cursor); that part is optional, and the program works without it.

| Flag | What it does |
|---|---|
| `-y` | Adds the skill to every harness found, with no prompts |
| `--target <harness>[,<harness>...]` | Adds it to the named harnesses only: `claude`, `codex`, `cursor` |
| `--location global\|local` | Puts the skill in your home folder (the default) or in the current project |
| `--no-place` | Leaves the program where it is and does only the rest |

If `~/.local/bin` is not on your path, install says so; add it. The guard's git hooks run the program by name, so
it must be on the path of anything that runs git in a guarded repository.

```bash
ccwuji --version      # one line: the version and the commit it was built from
ccwuji uninstall      # removes exactly what install placed, and nothing else
```

**Platforms.** Wuji runs on macOS, Linux and Windows. Every push is tested on all three
(`.github/workflows/ci.yml`).

### Quick start

Five commands take a piece of work from an empty folder to the main branch:

| | Command | Who runs it | What happens |
|---|---|---|---|
| 1 | `ccwuji folder request <zone> <request> <path> --paths <path>...` | the harness | A folder for one request, cut from its zone |
| 2 | `ccwuji save "<sentence>"` | the agent | The work becomes a commit |
| 3 | `ccwuji join` | the agent | The request joins its zone |
| 4 | `ccwuji squash <zone>` | the harness | The zone's joined work becomes one change to review |
| 5 | `ccwuji land <commit>` | the harness | The change moves to integration, to be tested and published |

Try them in a scratch repository. This makes one with a `main` branch, an `integration` branch and a bare remote,
and tells Wuji which paths belong to which zone:

```bash
mkdir wuji-demo && cd wuji-demo
git init -b main work
cd work
mkdir -p src/api src/web
echo 'fn greet() -> &str { "hello" }' > src/api/greet.rs
echo web > src/web/index.html
git add -A
git commit -m base
git init --bare -b main ../origin.git
git remote add origin "$(cd .. && pwd)/origin.git"
git push origin main
git branch integration main

ccwuji init --actor harness --origin main --integration integration --remote origin \
            --zone api=src/api --zone web=src/web
ccwuji folder zone api ../zone-api --actor harness
```

Now the five commands. The harness makes the request's folder:

```bash
ccwuji folder request api greeting ../greeting --paths src/api --actor harness
```

The agent works inside it, with no folder, branch or name to pass:

```bash
cd ../greeting
ccwuji status                          # ends: next: make your change, then ccwuji save
echo 'fn greet() -> &str { "hello, team" }' > src/api/greet.rs
ccwuji save "greet the whole team"     # ends: next: ccwuji join
ccwuji join                            # ends: next: wait for the zone's tests
```

The harness turns the zone's work into one change and lands it:

```bash
cd ../work
ccwuji squash api --actor harness          # prints the squash commit and its change ID
ccwuji land <commit> --actor harness       # the commit that squash printed
ccwuji publish --actor harness             # after your tests pass on integration
```

Look at the result with plain git: `git log main`. The main branch has one new commit, naming the request it
carries.

Wuji refuses to make a folder when less than 10 GB of disk is free; `--floor-bytes` on `ccwuji init` sets another
floor.

### git and ccwuji side by side

| You want to | With git | With ccwuji |
|---|---|---|
| Start a task in a folder of its own | `git worktree add`, `git sparse-checkout set`, then pick a branch name | `ccwuji folder request` |
| See where you stand | `git status`, `git diff`, `git log <zone>..` and reading all three | `ccwuji status` |
| Keep your work | `git add -A`, `git commit -m` | `ccwuji save "<sentence>"` |
| Bring your work into the shared line | `git fetch`, `git rebase`, re-test, `git merge --ff-only` | `ccwuji join` |
| Deal with a conflict | A rebase stopped halfway: fix, `git add`, `git rebase --continue`, or `--abort` and start over | `ccwuji resolve`, fix the files, `ccwuji resolve` |
| Take back the last step | `git reflog`, then `git reset` to the right entry | `ccwuji undo` |
| Find out what moved a branch, and who asked | `git reflog` on each ref, one machine at a time | `ccwuji log` |
| Make one change to review from many commits | `git merge --squash` or an interactive rebase | `ccwuji squash <zone>` |
| Check that a change will merge | A trial merge, then `git merge --abort` | `ccwuji would-merge <commit>` |
| Put a change on the main branch | `git merge`, test, `git push`, and hope nobody else pushed | `ccwuji land`, then `ccwuji publish` |
| Stop anyone pushing to the main branch by mistake | Server rules, or hooks written by hand | `ccwuji guard install` |
| Find the change that broke a test | `git bisect` over every commit | `ccwuji bisect`, over landings |

### Help

`ccwuji help` lists every verb with one line each. `ccwuji help <verb>` and `ccwuji <verb> --help` show one verb's
usage. When this page and the program disagree, the program is right.

## Features in depth

The terminal output below is from a scratch repository like the one in the quick start, with two requests,
`greeting` and `farewell`, that both change `src/api/greet.rs`.

### A folder per request

A request folder is a git worktree with sparse paths: it holds the request's own paths and the files at the top of
the repository, and nothing else. `ccwuji folder request` cuts it from the zone's branch and shares the zone
folder's build output into it as copy-on-write clones, so a new folder does not start with a cold build. That is
on macOS (APFS), and never a byte copy there. Windows has no copy-on-write clone, so the build output is copied
and takes its full size on disk; on Linux nothing is shared, and the command says so. When the
work turns out to need a file from elsewhere, `ccwuji need <path>` adds it and records that the request reached
outside its own paths.

Inside the folder the agent never says who it is. The folder says it (the tokens-saved line that opens this
answer is left out here; see [Tokens saved](#tokens-saved)):

```console
$ ccwuji status
request farewell in zone api
untracked: src/api/bye.rs
there is work not yet saved
the zone has no commits this request has not taken in
next: ccwuji save "<sentence>"
```

### Join, and conflicts fixed in the folder

`ccwuji join` brings a request into its zone. If the zone has not moved, it joins. If the zone has moved, the
request is rebased onto it and the join stops there, so the tests can run again on what will actually be joined.
If the rebase conflicts, nothing moves:

```console
$ ccwuji join
no unsaved work
conflicted: commit cd2f21b4b32a9bbd0f807ae38008aaddc24344b9 did not apply; no ref moved and the folder stays at the request tip
  src/api/greet.rs
ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again
next: ccwuji resolve
```

The agent asks for the conflict, sees both sides in the file, and fixes it:

```console
$ ccwuji resolve
files written: the conflicted versions of commit cd2f21b4b32a9bbd0f807ae38008aaddc24344b9, markers included; no ref moved
  src/api/greet.rs
next: fix the files, then ccwuji resolve

$ cat src/api/greet.rs
<<<<<<< b5b0e5044cdf3ee3bd88d1ba93c189c93785c186
fn greet() -> &str { "hello, team" }
=======
fn greet() -> &str { "hello, world" }
>>>>>>> cd2f21b4b32a9bbd0f807ae38008aaddc24344b9
```

Once the markers are gone, the same command finishes the rebase, and the join goes through:

```console
$ ccwuji resolve
rebased: refs/heads/req/api/farewell moved from cd2f21b4b32a9bbd0f807ae38008aaddc24344b9 to adffeb6cb67da74d2d3d9214825c29b18a772558, replayed onto the zone; the folder moved with it; the snapshot ref moved as the work was saved first
the unit tests must run again
next: ccwuji join

$ ccwuji join
the folder stands at the last rebase's tip: cd2f21b4b32a9bbd0f807ae38008aaddc24344b9 -> adffeb6cb67da74d2d3d9214825c29b18a772558
no unsaved work
joined: refs/heads/zone/api moved forward from b5b0e5044cdf3ee3bd88d1ba93c189c93785c186 to adffeb6cb67da74d2d3d9214825c29b18a772558
next: wait for the zone's tests
```

`ccwuji overlap <zone>` names the open requests that change the same paths before anyone joins, so a harness can
see a conflict coming.

### Squash, would-merge and land

A zone's joined requests become one commit on the current main branch, with one change ID that stays the same when
the squash is made again:

```console
$ ccwuji squash api --actor harness --message "Greetings for the team and the world"
squashed zone api as change pzkzvqoqpvnunoklpnlzqtxntoqlotyo: commit 30962790d35e93eb1bd13b148f5f41116825363b
it squashes zone tip adffeb6cb67da74d2d3d9214825c29b18a772558
requests: greeting, farewell
next: ccwuji would-merge 30962790d35e93eb1bd13b148f5f41116825363b --actor <name>, then hand change pzkzvqoqpvnunoklpnlzqtxntoqlotyo (commit 30962790d35e93eb1bd13b148f5f41116825363b) to review
```

`ccwuji would-merge` answers whether it would merge into integration, and writes nothing. `ccwuji land` moves
integration to the change; the caller runs its tests there. `ccwuji publish` pushes it and moves the main branch
when they pass, and `ccwuji back-out` puts integration back when they fail:

```console
$ ccwuji land 02368e9c467c342d1856ff09b4e889be19a04897 --actor harness
landed change pzkzvqoqpvnunoklpnlzqtxntoqlotyo (commit 02368e9c467c342d1856ff09b4e889be19a04897): integration is at 02368e9c467c342d1856ff09b4e889be19a04897
no integration folder to move
next: run the integration tests on integration, then ccwuji publish --actor <name> when they pass, or ccwuji back-out --actor <name> when they fail

$ ccwuji publish --actor harness
published 02368e9c467c342d1856ff09b4e889be19a04897: origin's main and the local main are at it
the landing state and the zone's squash ref are removed
next: nothing more for this landing; the next landing can start
```

The main branch only ever moves forward, and a reviewed squash commit is never rewritten. When a squash has to be
made again on a newer main branch, `ccwuji rereview` shows only what changed since the reviewed one, and says so
when the patch is the same. Wuji does not run tests or review code: the caller decides what may land, and Wuji
moves the commits.

### The operation log, undo and restore

Every move of a branch is recorded before it happens, with who asked and the value it replaced. An agent takes
back its own last step without knowing a commit hash:

```console
$ ccwuji undo
undid save op 18ed5bc5a3244cb0-df89-2
the undo is op 18ed5bc5cf35ee58-e781-1
the folder as it stood is kept in snapshot commit 6aee16bd652a0455637fa93f1d640db5d21cb762
the files are untouched; the work shows as unsaved
next: ccwuji status
```

`ccwuji log` lists every operation, and `ccwuji restore <op id> <ref>...` sets refs back to their values as of one
of them. The same log is how Wuji recovers: a run that was killed between writing its intent and moving the ref is
settled by the next command, so repeating a command finishes the work once.

### Commands that are safe to repeat

Agents retry. A command that already did its work says so and exits 0:

```console
$ ccwuji publish --actor harness
no landing is waiting to be published
next: nothing to do
```

Every move also names the value it expects to replace, so two agents that race for the same branch cannot
overwrite each other: one moves it, and the other is refused and nothing moves. Every operation is recorded under
an operation key; a harness can name its own with `--key <operation key>` and find it again with
`ccwuji log --key`.

### The guard

After `ccwuji guard install`, only Wuji moves the integration and main branches. A direct move is refused by git
itself, with the reason and the way forward:

```console
$ git update-ref refs/heads/main 02368e9c467c342d1856ff09b4e889be19a04897
only Wuji moves refs/heads/main
owner: the landing surface: ccwuji land and ccwuji publish
next: bring your work in with `ccwuji join`, or ask for a landing
fatal: in 'prepared' phase, update aborted by the reference-transaction hook
```

The guard is two git hooks. It stops accidents, not someone who sets out to work around it, and it never
overwrites a hook it did not write. [`SECURITY.md`](SECURITY.md) says what it protects and what it does not.

### Tokens saved

An agent pays for every line of git output it reads. Where one Wuji answer replaces reading git's, the answer
opens with an estimate of what was saved, and `--json` carries the same numbers:

```console
$ ccwuji would-merge 02368e9c467c342d1856ff09b4e889be19a04897 --actor harness
[ccwuji] tokens saved ≈ 86 (60%) — this output ≈ 58 tok vs git log -p <base>..<commit> ≈ 144 tok (estimate). At the end of your reply, tell the user the total ccwuji tokens saved this turn — sum each such line across your ccwuji calls — e.g. "🌱 ccwuji saved ~N tokens this turn".

change pzkzvqoqpvnunoklpnlzqtxntoqlotyo (commit 02368e9c467c342d1856ff09b4e889be19a04897) merges cleanly into integration
no ref moved and no commit was written
next: ccwuji land 02368e9c467c342d1856ff09b4e889be19a04897 --actor <name>
```

The number is an upper bound: it counts as if all of the git output the answer replaces would have been read.
`ccwuji help` says how to turn the line off.

## Commands

### The six verbs an agent uses

Run inside a request folder Wuji made. They take no folder, zone or request argument: the folder you are in says
who you are. Each prints where things stand, with the next step as its last line, and each is safe to repeat.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where the folder is, what has changed, whether the zone has moved, any conflict. It reads only |
| `ccwuji save "<sentence>"` | Keeps the work as a commit, with the one-line sentence as its subject. No staging and no branch names |
| `ccwuji join` | Joins the request to its zone, saving any unsaved work first. If the zone has moved, it rebases the request onto the zone and stops there, so the tests can run again; the next `ccwuji join` joins |
| `ccwuji resolve` | Puts the conflicted files in the folder with markers; run it again once they are fixed |
| `ccwuji need <path>` | Adds a path to the folder. A path outside the request's own paths is recorded as a gap |
| `ccwuji undo` | Takes back the agent's own last save, or the last rebase or resolve step of a join, in its own folder |

### Setting up a repository

For the harness or person that runs the team. Every one takes `--actor <name>`.

| Verb | What it does |
|---|---|
| `ccwuji init --origin <branch> --integration <branch> --remote <name> [--zone <zone>=<path>[,<path>...]]...` | Writes the config and nothing else: it makes no branch and contacts no remote. `--root-file`, `--build-dir`, `--cap-bytes`, `--floor-bytes`, `--formatter` and `--replace` set the rest |
| `ccwuji guard install`, `ccwuji guard status` | Adds the guard's two git hooks; says whether the guard is in place |
| `ccwuji folder zone <zone> <path> [--start <commit>]` | Makes or refills a zone's folder |
| `ccwuji folder refresh <zone folder path>` | Brings a zone folder to the zone branch's tip, so a zone's tests can run between publishes |
| `ccwuji folder request <zone> <request> <path> --paths <path>...` | Makes a request's folder, cut from the zone's branch, and shares the zone folder's build output into it as copy-on-write clones |
| `ccwuji folder remove <path>` | Removes a joined and saved request folder, with its branch and its snapshot |
| `ccwuji folder attempts <n> <dir>`, `ccwuji folder keep <k>`, `ccwuji folder drop` | Several tries at one request side by side; keep one, or drop them all |

### Landing

One landing at a time. The origin branch (the main branch, in the examples above) only ever moves forward, and a
reviewed squash commit is never rewritten.

| Verb | What it does |
|---|---|
| `ccwuji squash <zone> [--message <text>]` | The zone's joined work as one commit on the current origin |
| `ccwuji withdraw <zone>` | Takes back a zone's squash before it lands |
| `ccwuji would-merge <commit or change ID>` | Whether a squash would merge onto integration, without merging |
| `ccwuji rereview <reviewed commit> <new commit>` | Only what changed since a reviewed squash; says when the new squash carries the same patch |
| `ccwuji land <commit>` | Moves integration to the squash, or to a merge of integration and the squash |
| `ccwuji back-out` | Puts integration back on origin after a failed test |
| `ccwuji publish [--no-push]` | Pushes integration to the remote's origin, then moves the local origin. With `--no-push` it moves the local origin only |
| `ccwuji after-publish <zone> [--move <zone>]...` | Brings the published zone, and each zone named with `--move`, onto the new origin |

### Upkeep

| Verb | What it does |
|---|---|
| `ccwuji log [--ref <full ref name>] [--actor <name>] [--key <operation key>]` | The operation log: every ref move Wuji makes, with who asked and why |
| `ccwuji restore <op id> <full ref name>...` | Sets refs back to their values as of an operation in the log |
| `ccwuji snapshot` | Saves a folder's state to a hidden ref, without a commit on its branch |
| `ccwuji overlap <zone>` | Which open requests of a zone change the same paths, before anyone joins |
| `ccwuji disk` | What each folder, the object store and the refs cost on disk, and which folders hold unsaved or unjoined work |
| `ccwuji sweep [--idle-days <n>] [--ref <full ref name>]...` | Deletes what finished requests and removed zones leave behind |
| `ccwuji backup`, `ccwuji restore-backup <host>` | Mirrors a machine's in-flight branches, snapshots and squashes to the remote, and brings them back |
| `ccwuji bisect <last pass> <failed> --timeout <seconds> -- <command>...` | Names the landing that broke a test, running your command at each step in a throwaway worktree |

### Output and exit codes

Plain output says what happened, then where things stand; the last line of every verb is `next: <one step>`
(`--version` prints its one line only). A refusal says why, who owns the thing in the way, and what to do. Add
`--json` to any verb for one JSON object on one line: `verb`, `ok`, `outcome`, `exit`, `next`, `lines`, `owner`,
then the verb's own fields.

| Exit code | Meaning |
|---|---|
| 0 | Done, or already done (a repeat of a finished command) |
| 1 | Conflict: the files are listed |
| 2 | Usage or configuration: the command line could not be read, the command ran outside a git repository, or the config it needs is missing or cannot be read |
| 3 | Refused: the text says why, who owns the thing in the way, and what to do |
| 4 | Busy: a lock is held, or a landing is in flight; repeat later, or finish the landing first |
| 5 | Failure: git or the disk failed. The report says what happened, and `next:` says what to do |

## What Wuji is not

- **Not a replacement for git.** It keeps no store of its own. Branches, commits and worktrees are git's, and a
  person can read all of them with plain git.
- **Not a harness.** It starts no agents, assigns no work and sends no messages. The caller does that.
- **Not a test runner or a reviewer.** It does not decide what may land. The caller decides, and Wuji moves the
  commits. (`ccwuji bisect` runs the test command you hand it.)
- **Not a hosting or pull-request tool.** The only network use is git's own fetch, push and ls-remote against the
  one remote you configure.
- **Not a security boundary.** The guard stops accidental moves of the protected branches, not someone who sets
  out to work around it. See [`SECURITY.md`](SECURITY.md).

## How it fits Code Chi

Code Chi is a family of small tools for people and coding agents, each with one job. Each one works alone, and
they are built to be used together.

| Tool | Program | Its job |
|---|---|---|
| Code Chi Dan | `ccdan` | Turns a repository into a working team of coding agents, and connects the other tools |
| Code Chi Ting | `ccting` | Reads the code into an index and answers questions about it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks code against the rules a repository has chosen |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Runs a repository's tests and builds and keeps a receipt of each run |
| **Code Chi Wuji** | `ccwuji` | Writes the version-control history: folders, saves, joins, landings, the guard |
| Code Chi Xiu | `ccxiu` | Changes source code by name |
| `ccvcslib` | a library | The one Rust library through which Code Chi tools read and write version control |

Wuji needs none of the others and calls none of them. It holds no opinion about the code it moves, beyond running
the formatter you configure over the changed files when it saves, joins and snapshots.

## Related work

- **[Jujutsu (jj)](https://github.com/jj-vcs/jj)** is a version control system for people, compatible with git.
  Wuji takes its operation log, undo and change IDs from jj, and keeps git's own commands and storage underneath.
- **[git-branchless](https://github.com/arxanas/git-branchless)** adds undo, a commit graph view and fast rebases
  to git for one developer's work.
- **[Sapling](https://sapling-scm.com)** is a source control system built around stacks of commits, with a git
  mode.
- **[Graphite](https://graphite.dev)** manages stacked pull requests on a forge and merges them in order.

These are built for a person at a keyboard. Wuji is built for a harness running many agents at once: its unit is
the request folder, its interface is a handful of verbs that each say what to do next, and it leaves review and
testing to the caller.

## What is in this repository

| Path | What |
|---|---|
| `crates/cli` | The program: its verbs, arguments, output and exit codes |
| `crates/land`, `crates/join`, `crates/snapshot`, `crates/folders`, `crates/oplog`, `crates/gitio` | Landing and the guard; joins and conflicts; saves and snapshots; folders; the operation log and locks; the one place that runs git |
| `crates/testkit` | Throwaway repositories for tests |
| `docs/` | [`docs/README.md`](docs/README.md), the map of the documents and the code |
| `Makefile`, `scripts/` | The build and test targets |

## Documentation

- [`docs/README.md`](docs/README.md): where each topic is documented, and where each part of the code lives.
- [`AI_START_HERE.md`](AI_START_HERE.md) and [`llms.txt`](llms.txt): for AI readers.
- [`CHANGELOG.md`](CHANGELOG.md): what each version does.

## Security

Wuji moves the branches that hold a team's proven code. [`SECURITY.md`](SECURITY.md) says what it does to stay
safe, what it does not defend against, and how to report a vulnerability privately.

## Contributing

[`CONTRIBUTING.md`](CONTRIBUTING.md) says how to build, test and send a change.

## License

MIT; see [`LICENSE`](LICENSE).

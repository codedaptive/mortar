<!-- Hero image slot: the Code Chi family cover graphic goes here when it lands.
<img src="docs/assets/wuji-hero.png" alt="Code Chi Wuji: version-control history for teams of coding agents, with plain git." width="100%">
-->

<div align="center">

# Code Chi Wuji

### Version-control history for teams of coding agents, written with plain git.

</div>

Several coding agents in one repository collide: they overwrite each other's files, rebase each other's work, and
push to the branch that was supposed to hold proven code. Git has every tool needed to keep them apart, and every
one of them is easy for an agent to get wrong.

Code Chi Wuji (`ccwuji`) writes that history for them. It makes the folder each agent works in, saves its work,
joins a request to its zone, squashes a zone's work, lands it, and guards the branches that hold proven code. An
agent needs six verbs and never types a git write command.

The repository stays plain git throughout: any git tool keeps working, and every folder is an ordinary git
worktree. Wuji runs `git` as a program and links no git library.

[![release](https://img.shields.io/github/v/tag/codedaptive/wuji?label=release&color=success)](https://github.com/codedaptive/wuji/tags)
![platforms](https://img.shields.io/badge/platforms-macOS%20·%20Linux-blue)
![license](https://img.shields.io/badge/license-MIT-success)

> **Release status.** The first release under the `ccwuji` name is being cut. `main` holds 0.3.0, the last version
> before the rename: built from it, the program is named `mortar`, and it answers to that name wherever this page
> says `ccwuji`. The verbs, flags, output and exit codes are the same.

## What it is

- **For a harness, or a person, that runs several coding agents in one repository.** Wuji gives each agent a folder
  of its own, holding only the paths its request needs, and gives the harness the verbs that move finished work
  toward the main branch: squash, land, publish.
- **For a coding agent working in a folder Wuji made.** It uses six verbs. Each one prints where things stand and
  ends with `next:`, the one step to take.
- **For an AI deciding whether Wuji helps it.** Read [`AI_START_HERE.md`](AI_START_HERE.md); the index for machine
  readers is [`llms.txt`](llms.txt).

Two words it uses in a fixed sense. A **zone** is a part of the repository one group of agents owns. A **request**
is one piece of work in a zone; it has its own folder and its own branch.

What it is not:

- **Not a replacement for git.** It keeps no store of its own. Branches, commits and worktrees are git's, and a
  person can read all of them with plain git.
- **Not a harness.** It starts no agents, assigns no work and sends no messages. The caller does that.
- **Not a test runner or a reviewer.** It does not decide what may land. The caller decides, and Wuji moves the
  commits. (`ccwuji bisect` runs the test command you hand it.)
- **Not a hosting or pull-request tool.** The only network use is git's own fetch, push and ls-remote against the
  one remote you configure.
- **Not a security boundary.** The guard stops accidental moves of the protected branches, not someone who sets
  out to work around it. See [`SECURITY.md`](SECURITY.md).

**Platforms.** Wuji is built for macOS, Linux and Windows. 0.3.0 runs on macOS and Linux. Windows support is in
progress and arrives in a 0.x release.

## Install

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

## Quick start

Try it in a scratch repository. This makes one with a `main` branch, an `integration` branch and a bare remote:

```bash
mkdir wuji-demo && cd wuji-demo
git init -b main work
cd work
mkdir -p src/a src/b
echo a > src/a/a.txt
echo b > src/b/b.txt
git add -A
git commit -m base
git init --bare -b main ../origin.git
git remote add origin "$(cd .. && pwd)/origin.git"
git push origin main
git branch integration main
```

Set Wuji up, make zone `a` a folder, and make one request folder in it:

```bash
ccwuji init --actor me --origin main --integration integration --remote origin \
            --zone a=src/a --zone b=src/b
ccwuji folder zone a ../zone-a --actor me
ccwuji folder request a r1 ../r1 --paths src/a --actor me
```

Now work as an agent would, inside the request folder:

```bash
cd ../r1
ccwuji status                    # ends: next: make your change, then save
echo hello > src/a/hello.txt
ccwuji save "add hello"          # ends: next: join
ccwuji join                      # ends: next: wait for the zone's tests
```

The request's commit is now on the branch `zone/a`. Look with plain git: `git log zone/a`.

Wuji refuses to make a folder when less than 10 GB of disk is free; `--floor-bytes` on `ccwuji init` sets another
floor.

## Commands

`ccwuji help` lists every verb with one line each; `ccwuji help <verb>` and `ccwuji <verb> --help` show one verb's
usage. When this page and the program disagree, the program is right.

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

One landing at a time. The origin branch only ever moves forward, and a reviewed squash commit is never rewritten.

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
| 1 | Refused |
| 2 | Conflict: the files are listed |
| 3 | Busy: a lock is held, or a landing is in flight; repeat later, or finish the landing first |
| 4 | Usage: the command line could not be read |
| 5 | Failure: git or the disk failed. The report says what happened, and `next:` says what to do |

### The guard

After `ccwuji guard install`, only Wuji moves the integration and origin branches. A direct `git update-ref`,
`git commit` or `git push` against them is refused. Every move Wuji makes of them names the value it expects to
replace, so two movers cannot overwrite each other. Wuji never overwrites a git hook it did not write.
[`SECURITY.md`](SECURITY.md) says what the guard protects and what it does not.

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

# WO-cli-help: ccwuji help (Bob, 2026-11-18, general.log:1824)

Bob: "Wuji has no help. On main 3cb276d5, 'ccwuji help' and 'ccwuji --help' answer 'unknown verb', and 'ccwuji status
--help' runs status. … 'ccwuji help', 'ccwuji --help' and 'ccwuji <verb> --help' print the verbs with one line each,
and a verb's usage, and change nothing. Temperare's 'tm help' and Tessera's 'help [command]' are the models. It goes
in the README once it lands." Models: `tm help` (each command's usage line); tessera's program help (one line per
command; `help <cmd>` runs `<cmd> --help`; tessera crates/cli-support/src/program_help.rs). S-175 settles what Bob's
text leaves open.

## The calls
- **The verb list:** `ccwuji help`, `ccwuji --help` and `ccwuji -h` print the program help.
- **One verb:** `ccwuji help <verb>`, `ccwuji <verb> --help` and `ccwuji <verb> -h` print that verb's help. `--help`
  or `-h` anywhere among a verb's arguments counts.
- **Changes nothing:** the shell answers help before anything else (config, folder context, lock, recover, snapshot).
  It reads no repository and writes nothing, so it works in any directory, inside a repository or not.
  `ccwuji save --help` in a folder with unsaved work saves nothing.
- Exit 0. `ccwuji help <unknown>` is exit 2 with the verbs listed (01:15). `ccwuji help` with more than one argument
  is exit 2.
- `--json`: one object {verb: "help", ok, outcome: "help", next, verbs: [{name, group, line, usage}]}, holding one
  verb's entry for a verb's help.

## The program help
The usage line `ccwuji <verb> [args] [--json] [--key <operation key>] [--actor <name>]`, then the verbs in four
groups. Each verb gets its usage and one line, in the words below (S-175). The last line is `next: ccwuji status` (01
"Output").

**Agent verbs (run in your request folder)**
| Verb | Line |
|---|---|
| `status` | where you are, what you changed, whether your zone moved, anything conflicted, and the next step |
| `save "<sentence>"` | keep your work as a commit |
| `join` | join your request to its zone; rebased if the zone moved |
| `resolve` | write the conflicted files into your folder with markers; run again when fixed |
| `need <path>` | add a path to your folder |
| `undo` | take back your own last step |

**Folder and upkeep verbs (for the harness)**
| Verb | Line |
|---|---|
| `init` | write this repository's Wuji config |
| `folder zone\|request\|remove\|attempts\|keep\|drop\|refresh` | make, refresh and remove zone, request and attempt folders |
| `snapshot` | save the folder's state to its hidden ref |
| `overlap <zone>` | which open requests in a zone change the same files |
| `disk` | disk use per folder, the store, and what a sweep frees |
| `sweep` | clear refs a sweep may drop, and idle build output with `--idle-days` |
| `log` | the operation log |
| `restore <op id> <ref>...` | restore refs from the operation log |

**Landing verbs (for the landing script)**
| Verb | Line |
|---|---|
| `squash <zone>` | make a zone's squash |
| `would-merge <commit or change ID> [--with ...]...` | say whether it would merge into integration |
| `rereview <reviewed commit> <new commit>` | the diff since a reviewed squash |
| `land <commit>` | land a squash on integration |
| `back-out` | put integration back on origin |
| `publish` | push integration to origin |
| `after-publish <zone> [--move <zone>]...` | bring zones onto the new origin |
| `guard install\|status` | the git hooks that keep integration and origin to Wuji |
| `guard-hook <name>` | run by git's hooks, not by hand |
| `bisect <last pass> <failed> --timeout <s> -- <command>...` | find the landing that broke a test |
| `backup`, `restore-backup <host>` | make a backup; restore from one |
| `commit-files <path>... [--message <text>]` | commit named files onto the zone, or onto integration inside a landing (M9 G8; after bisect in the usage verb list; its notes in verb_notes.rs say, among other things, that it is refused while a zone folder's index holds staged changes other than its own stopped run's, which answer same with next `git restore --staged -- <paths>`, S-237 (3), S-238) |

**Setup**
| Verb | Line |
|---|---|
| `install`, `uninstall` | place ccwuji and offer skill wiring; remove what install placed (07) |
| `help [<verb>]` | this list, or one verb's usage |
| `--version` | the version and the commit (07) |

The install, uninstall and `--version` rows are listed once WO-cli-install is in the same build.

## The operator's flow: `ccwuji help operator` (ADR 0031)
Bob, creator #7777: one documented operator flow, with a quick start as short as the agent's, so adoption needs no
harness. `ccwuji help operator` prints it; the README's operator quick start is the same text (the Backporter's).
It changes nothing and reads no repository, as every help does; `--json` is the usual report object (01) with
`next` "ccwuji init", the steps as its `lines` and `topic` "operator" in place of `verbs`. The text, in this
order, each step one command and one line on what it does:
1. Set up once: `ccwuji init --origin main --integration integration --remote origin --zone <zone>=<path>...
   --require-land approval --require-publish tests-passed --actor <you>`, then `ccwuji guard install --actor <you>`.
2. One folder per zone: `ccwuji folder zone <zone> <path> --actor <you>`.
3. One folder per piece of work, handed to an agent: `ccwuji folder request <zone> <request> <path> --paths
   <path>... --actor <you>`. The agent then runs only its six verbs.
4. Review a zone's work as one change: `ccwuji squash <zone> --actor <you>`; read it; `ccwuji evidence add approval
   <change ID> --actor <you>`.
5. Land it: `ccwuji would-merge <change ID> --actor <you>`, then `ccwuji land <commit> --actor <you>`.
6. Test integration, record it, publish: run your tests on integration; `ccwuji evidence add tests-passed <commit>
   --actor <you>`; `ccwuji publish --actor <you>`; `ccwuji after-publish <zone> --actor <you>`.
7. When something goes wrong: tests failed, `ccwuji back-out --actor <you>`; a ref in the wrong place, `ccwuji log`
   then `ccwuji restore <op id> <ref> --actor <you>`; a command killed part way, run it again; another machine's
   work, `ccwuji backup` and `ccwuji restore-backup <host>`.
The last line is `next: ccwuji init`. The program help's last group lists `help operator` with the line "the
operator's flow, from init to publish and recovery"; in `--json` its entry's `usage` is empty (`[]`), since it is a
topic of `help`, whose own usage line covers it. The tables above gain one row `evidence add|list` (landing
group, after `publish`: "record that a piece of evidence holds for a commit; list a commit's evidence and what the
rule still needs")
and `stats` (upkeep group, last in it: "how often requests needed paths outside their own").

## A verb's help
The verb's usage lines: the forms the shell already holds for it, as today's usage refusal prints after `next:`, one
line per form (folder, guard). Then the verb's line from the tables. Then the verb's notes, when it has any
(src/help/verb_notes.rs: squash's `--message` and its two misread shapes (S-219), publish's `--no-push` (S-217),
folder's refresh, would-merge's `--with` (G7; its full usage form stays in the usage line, the table term is kept
short so bisect stays the longest)): lines a reader of the usage would otherwise get wrong, kept out of the tables and
the usage forms so `ccwuji help` and the usage refusals stay as they are. `--json` help carries no notes. The last
line is `next: ccwuji status`. (Notes added 2026-11-23, Orc #4853: the code had them before the spec.)

## Tests (global rule 11, S-158)
- **ZUT:** argv to the help decision (which forms are help, which are exit 2); the program help's text and each verb's
  help text as data; the `--json` object.
- **RIT (Nagatha, cli_rit; S-136):** with the built binary:
  - `ccwuji help`, `ccwuji --help` and `ccwuji resolve --help` outside any repository: exit 0;
  - `ccwuji save --help` in a request folder with unsaved work: exit 0, nothing saved, no op written;
  - `ccwuji help nosuch`: exit 2.

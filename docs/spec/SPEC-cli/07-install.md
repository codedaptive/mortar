# WO-cli-install: install, uninstall, --version (Bob, 2026-11-18, creator #3116)

Governed by: Bob's contract, creator #3116 (team/general.log:1821). It is modelled on `mootx01 install`, and tessera
(`ts`) and temperare (`tm`) follow the same contract. S-174 settles the points the contract leaves open. The cli
writes files and links with std. Its one git call is the project root for `--location local`, made through gitio.
Since the rename (ADR 0027) the binary has one name, `ccwuji`, so install places no second name and has no clash
with another program's short name to judge.

Windows (ADR 0030): install and uninstall work as below, with the home folder `USERPROFILE` in place of `HOME`
and the binary's file `ccwuji.exe` in `%USERPROFILE%\.local\bin`. SPEC-platforms, "The home folder" and "Install
and uninstall on Windows", gives what differs: no file mode, no package-manager prefix, the PATH note ignoring
case, a running `ccwuji.exe` that cannot be replaced, and uninstall moving a running `ccwuji.exe` aside. Their
tests run on Windows too, with `USERPROFILE` set to a temporary folder. `--version` is the same everywhere.

## ccwuji install
`ccwuji install [--no-place] [--target <harness>[,<harness>...]] [--mode skill] [--location global|local] [-y]`.
This is not an agent verb. It takes no `--actor`, needs no repository, config or lock, and records no op, since it
moves no ref (as guard-hook, 01 "Folder context"). It runs from any directory.

1. **Placement.** The real file is `ccwuji` in `$HOME/.local/bin`, placed without root: install copies the running
   binary's bytes beside it and renames them in, making the folders it needs.
   - Placement is skipped when the running binary's path is under a package-manager prefix (`/opt/homebrew`,
     `/usr/local`), as `mootx01 --no-place` does. `--no-place` forces the skip.
   - A `ccwuji` already there that is Wuji (S-147's test: its canonical path is this binary's, or its bytes carry
     WUJI_MARKER; the file is read, never run) is replaced. That is an upgrade. When the bytes are the same,
     nothing changes.
   - A `ccwuji` there that is not Wuji is refused (S-174).
   - What an install made before the rename (`$HOME/.local/bin/mortar`, its `mr` link, `$HOME/.local/state/mortar`)
     is not this install's: it is neither read nor removed.
2. **Config and state.** `$HOME/.config/ccwuji` and `$HOME/.local/state/ccwuji` hold only what install writes and the
   tokens-saved record (01, ADR 0028). Install's is its record, `$HOME/.local/state/ccwuji/install.json`; the
   tokens-saved record's are `savings.jsonl` and its `config.json`, which install neither writes nor removes. A
   repository's config
   (`<git-common-dir>/wuji/config.json`, 01 "Config", S-70) and its op log stay in that repository (S-174).
3. **Harness wiring** is offered, never required: the bare binary works alone.
   - The harnesses are claude, codex and cursor. One is detected when its folder (`.claude`, `.codex`, `.cursor`)
     is in HOME.
   - `--target` is a comma list of detected harnesses. A name not detected is refused (exit 3) and an unknown name
     is a usage error (exit 2), both before anything is written.
   - By default, install offers an interactive picker of the detected harnesses when stdin and stdout are a
     terminal. With no terminal and neither `--target` nor `-y`, it wires nothing and the report says how to
     (`--target`, `-y`) (S-174).
   - `-y` installs everything detected, with no prompts.
4. **Mode.** `--mode skill` is the only mode Wuji offers, and the default; `mcp` and `both` are Tessera's (exit 2).
   The skill file goes where mootx01's install map puts a skill for each harness (S-174):

   | Harness | `--location global` (default) | `--location local` |
   |---|---|---|
   | claude | `~/.claude/skills/ccwuji/SKILL.md` | `<project>/.claude/skills/ccwuji/SKILL.md` |
   | codex | `~/.agents/skills/ccwuji/SKILL.md` | `<project>/.agents/skills/ccwuji/SKILL.md` |
   | cursor | `~/.cursor/skills/ccwuji/SKILL.md` | `<project>/.cursor/skills/ccwuji/SKILL.md` |

   `<project>` is the git toplevel holding the current directory (gitio), or the current directory outside a
   repository. A skill file already there is replaced only when install's record lists it or its text is the same;
   any other file is refused (S-174).
5. **The skill text** is compiled into the binary, so it matches the installed version. The words are in
   07-install-skill.md. It says:
   - an agent works in its request folder with the six verbs (mission line 11), each with what it gives (feature
     list §1's table), and never types a git write command;
   - `ccwuji status` gives the next step, and every verb's last line is `next:`;
   - a conflicted `ccwuji join` lists the files; `ccwuji resolve` writes them into the folder with markers; the agent
     fixes them, runs `ccwuji resolve` again, then `ccwuji join` (03);
   - the landing verbs are not an agent's (feature list §1).
6. **Sequence.** Every refusal is found before anything is written, so nothing is left half-done. Then come
   placement and the skill files. The record is written last, listing each placed item: its path, its kind (file or
   dir) and a file's hash.
   - Every folder install creates is a `dir` item: `~/.local/bin`, `~/.local/state/ccwuji`, a skill's `ccwuji`
     folder, `~/.agents` and the folders on the way down. A folder that already existed is not install's and is not
     listed (S-177).
   - A repeat install keeps the earlier record's items and adds its own.
   - A refused install, or a placement or skill write that fails (exit 5), leaves the record as it was and removes
     the folders this run made that are still empty, so a repeat starts from where the last good install left off.
     This holds on every platform (SPEC-platforms, "Install and uninstall on Windows").
   - When `$HOME/.local/bin` is not on PATH, the report says so and its `next:` is to add it. Until then, `ccwuji`
     can't be found, and the guard hooks, which exec `ccwuji`, refuse every move they guard (01 "Names").
   - With placement skipped and no `ccwuji` on PATH that is this binary, the report says so, and its `next:` is to
     add the package's bin folder to PATH (S-177).
7. **Output and exit codes**, as 01.
   - One line per item: placed, replaced, unchanged, written, wiring skipped. The last line is `next:`. `--json`
     gives one object with the items.
   - Exit 0: done, or already done (a repeat with the same binary changes nothing).
   - Exit 3: refused, naming what is in the way, whose it is, and the next step.
   - Exit 2: usage. Exit 5: the disk failed.

## ccwuji uninstall
`ccwuji uninstall` removes exactly what install placed, by install's record, and nothing else: the binary, the skill
files and the folders it created. Wuji has no MCP entries.
- Each item is removed only while it is still what install placed: a file's hash still matches. An item that has
  changed since is left in place and named.
- Then it removes the record, then each recorded folder that is empty, deepest first. A folder something else now
  uses is not empty, so it stays (S-177).
- With no record, there is nothing to remove: exit 0, saying so.
- The guard hooks and config that `ccwuji guard install` and `ccwuji init` wrote in repositories are not install's.
  They stay.
- Output and exit codes as install's. Its lines add `moved`, on Windows only: the running binary renamed into the
  temporary folder. Its words, its `--json` item (`action`, `path`, `to`, `note`) and the line when that rename
  fails too are in SPEC-platforms, "Install and uninstall on Windows".

## --version
`ccwuji --version` prints one line, `ccwuji <crate version> <commit>`, and exits 0 (S-174; PLAN-finish-wuji step 4).
- The commit is the one the binary was built from, as 12 hex digits, or `unknown` when the build could not read it.
  How it is embedded is the lane's choice.
- There is no `next:` line: scripts read this one, an exception like guard-hook's silence (01 "Output").
- `--json`: one object, {verb: "version", ok, version, commit}.

## Tests (Bob's list; kinds by global rule 11 and S-158)
- **ZUT:** the plan as data. Its inputs are what install sees: the running binary's path, the prefixes, the harness
  folders present, terminal or not, the flags, the record and what is in the way. Its outputs are the actions and
  refusals. Also uninstall's plan, from the record and what is on disk, and the `--version` line.
- **ZIT (cli zone):** install and uninstall applied to a temporary HOME, covering:
  - placement, and placement skipped under a fake package-manager prefix;
  - a `ccwuji` there that is not Wuji, refused with nothing written;
  - an install from before the rename left as it was;
  - harness detection on fake config folders;
  - refusals that leave nothing written;
  - uninstall leaving an item that changed;
  - folders install created removed by uninstall, a folder that already existed or is not empty left in place.

  Install then uninstall leaves the HOME as it was.
- **RIT (Nagatha, cli_rit; S-136):** the built binary with HOME set to a temporary folder runs `ccwuji install -y`,
  then `ccwuji uninstall`.
- No test touches the real HOME or PATH: none writes into the real HOME or into a folder on the real PATH, and
  none changes the environment of the process running the tests. Each install and uninstall test makes its own
  temporary HOME and removes it. This holds for every cli test, not install's alone. Reading is not touching: a
  test may hand the program it runs the real PATH after its own folders, so git is found.

## Done (creator #3116)
WO-cli-install has landed, and Orc has run `ccwuji install -y` on this Mac and reported to creator. Orc installs from
the build make produces; a `--release` build needs Bob's word (product.md).

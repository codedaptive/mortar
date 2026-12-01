# WO-cli-install: install, uninstall, --version (Bob, 2026-11-18, creator #3116)

Governed by: Bob's contract, creator #3116 (team/general.log:1821). It is modelled on `mootx01 install`, and tessera
(`ts`) and temperare (`tm`) follow the same contract. S-174 settles the points the contract leaves open. The cli
writes files and links with std. Its one git call is the project root for `--location local`, made through gitio.

Windows: install has no Windows form yet. On Windows, `mr install` and `mr uninstall` are refused, exit 3, naming
that, with nothing read or written; their tests are gated off Windows for that reason (SPEC-platforms, ADR 0024).
Like every exit 3 (item 8 below), the refusal names the next step: run mortar from where it is, since the binary
runs from the folder it was built or copied into. `--version` is the same everywhere. The binary's Windows name,
folder and PATH are a design still to be made.

## mr install
`mr install [--no-place] [--short-name] [--target <harness>[,<harness>...]] [--mode skill] [--location global|local] [-y]`
(`mortar install` alike). This is not an agent verb. It takes no `--actor`, needs no repository, config or lock, and
records no op, since it moves no ref (as guard-hook, 01 "Folder context"). It runs from any directory.

1. **Placement.** The real file is `mortar` in `$HOME/.local/bin`, placed without root: install copies the running
   binary's bytes beside it and renames them in, making the folders it needs.
   - Placement is skipped when the running binary's path is under a package-manager prefix (`/opt/homebrew`,
     `/usr/local`), as `mootx01 --no-place` does. `--no-place` forces the skip.
   - A `mortar` already there that is Mortar (S-147's test: its canonical path is this binary's, or its bytes carry
     MORTAR_MARKER; the file is read, never run) is replaced. That is an upgrade. When the bytes are the same,
     nothing changes.
   - A `mortar` there that is not Mortar is refused (S-174).
2. **Config and state.** `$HOME/.config/mortar` and `$HOME/.local/state/mortar` hold only what install writes. Today
   that is install's record, `$HOME/.local/state/mortar/install.json`. A repository's config
   (`<git-common-dir>/mortar/config.json`, 01 "Config", S-70) and its op log stay in that repository (S-174).
3. **Short name.** `mr` is a symlink to the long name, never a hardlink, so an upgrade carries it.
   - With placement, the link is `$HOME/.local/bin/mr` -> `$HOME/.local/bin/mortar`.
   - With placement skipped, the link points at the long name where it stands on PATH, not at a versioned folder
     behind it such as Homebrew's Cellar. If no `mortar` on PATH is this binary, no link is made. The report says
     so, and its `next:` is to add the package's bin folder to PATH (S-177).
   - Before linking, install reads the first `mr` on PATH (first_on_path; read, never run). If it belongs to another
     program (it fails S-147's test, like myrepos' `mr`), install skips the link and says so, naming `mortar` as the
     way in. `--short-name` forces the link anyway.
   - An `mr` on PATH that is Mortar is no clash.
   - A file at `$HOME/.local/bin/mr` that is neither this link nor Mortar is never replaced, with `--short-name`
     included (S-174). It is a refusal only when install would make the link (no clash on PATH, or `--short-name`).
     When the link is skipped anyway, it is reported as the clash skip, exit 0 (S-177).
4. **Harness wiring** is offered, never required: the bare binary works alone.
   - The harnesses are claude, codex and cursor. One is detected when its folder (`.claude`, `.codex`, `.cursor`)
     is in HOME.
   - `--target` is a comma list of detected harnesses. A name not detected is refused (exit 3) and an unknown name
     is a usage error (exit 2), both before anything is written.
   - By default, install offers an interactive picker of the detected harnesses when stdin and stdout are a
     terminal. With no terminal and neither `--target` nor `-y`, it wires nothing and the report says how to
     (`--target`, `-y`) (S-174).
   - `-y` installs everything detected, with no prompts.
5. **Mode.** `--mode skill` is the only mode Mortar offers, and the default; `mcp` and `both` are Tessera's (exit 2).
   The skill file goes where mootx01's install map puts a skill for each harness (S-174):

   | Harness | `--location global` (default) | `--location local` |
   |---|---|---|
   | claude | `~/.claude/skills/mortar/SKILL.md` | `<project>/.claude/skills/mortar/SKILL.md` |
   | codex | `~/.agents/skills/mortar/SKILL.md` | `<project>/.agents/skills/mortar/SKILL.md` |
   | cursor | `~/.cursor/skills/mortar/SKILL.md` | `<project>/.cursor/skills/mortar/SKILL.md` |

   `<project>` is the git toplevel holding the current directory (gitio), or the current directory outside a
   repository. A skill file already there is replaced only when install's record lists it or its text is the same;
   any other file is refused (S-174).
6. **The skill text** is compiled into the binary, so it matches the installed version. The words are in
   07-install-skill.md. It says:
   - an agent works in its request folder with the six verbs (mission line 11), each with what it gives (feature
     list §1's table), and never types a git write command;
   - `mr status` gives the next step, and every verb's last line is `next:`;
   - a conflicted `mr join` lists the files; `mr resolve` writes them into the folder with markers; the agent fixes
     them, runs `mr resolve` again, then `mr join` (03);
   - the landing verbs are not an agent's (feature list §1).

   The file install writes names `mr` only when, once install is done, the first `mr` on PATH is Mortar. The link
   install made counts, at its folder's place on PATH. In every other case it names `mortar`: another program owns
   `mr`, no link was made, `--short-name` linked behind a foreign `mr` earlier on PATH, or `$HOME/.local/bin` is
   not on PATH (S-174 (3), S-177).
7. **Sequence.** Every refusal is found before anything is written, so nothing is left half-done. Then come
   placement, the link and the skill files. The record is written last, listing each placed item: its path, its kind
   (file, link or dir), a link's target and a file's hash.
   - Every folder install creates is a `dir` item: `~/.local/bin`, `~/.local/state/mortar`, a skill's `mortar`
     folder, `~/.agents` and the folders on the way down. A folder that already existed is not install's and is not
     listed (S-177).
   - A repeat install keeps the earlier record's items and adds its own.
   - When `$HOME/.local/bin` is not on PATH, the report says so and its `next:` is to add it. Until then, `mortar`
     and `mr` can't be found, and the guard hooks exec `mortar` (01 "Names").
8. **Output and exit codes**, as 01.
   - One line per item: placed, replaced, unchanged, linked, link skipped (and why), written, wiring skipped. The
     last line is `next:`. `--json` gives one object with the items.
   - Exit 0: done, or already done (a repeat with the same binary changes nothing).
   - Exit 3: refused, naming what is in the way, whose it is, and the next step.
   - Exit 2: usage. Exit 5: the disk failed.

## mr uninstall
`mr uninstall` (`mortar uninstall` alike) removes exactly what install placed, by install's record, and nothing else:
the binary, the link, the skill files and the folders it created. Mortar has no MCP entries.
- Each item is removed only while it is still what install placed: a link still points where install pointed it, a
  file's hash still matches. An item that has changed since is left in place and named.
- Then it removes the record, then each recorded folder that is empty, deepest first. A folder something else now
  uses is not empty, so it stays (S-177).
- With no record, there is nothing to remove: exit 0, saying so.
- The guard hooks and config that `mr guard install` and `mr init` wrote in repositories are not install's. They
  stay.
- Output and exit codes as install's.

## --version
`mr --version` and `mortar --version` print one line, `mortar <crate version> <commit>`, and exit 0 (S-174).
- The commit is the one the binary was built from, as 12 hex digits, or `unknown` when the build could not read it.
  How it is embedded is the lane's choice.
- There is no `next:` line: scripts read this one, an exception like guard-hook's silence (01 "Output").
- `--json`: one object, {verb: "version", ok, version, commit}.

## Tests (Bob's list; kinds by global rule 11 and S-158)
- **ZUT:** the plan as data. Its inputs are what install sees: the running binary's path, the prefixes, PATH's first
  `mr` and whether it is Mortar, the harness folders present, terminal or not, the flags, the record and what is in
  the way. Its outputs are the actions and refusals. Also uninstall's plan, from the record and what is on disk, and
  the `--version` line.
- **ZIT (cli zone):** install and uninstall applied to a temporary HOME, covering:
  - placement, and placement skipped under a fake package-manager prefix;
  - the symlink, checked to be a link and not a hardlink;
  - the clash: a fake `mr` earlier on PATH, with and without `--short-name`;
  - harness detection on fake config folders;
  - refusals that leave nothing written;
  - uninstall leaving an item that changed;
  - folders install created removed by uninstall, a folder that already existed or is not empty left in place.

  Install then uninstall leaves the HOME as it was.
- **RIT (Nagatha, cli_rit; S-136):** the built binary with HOME set to a temporary folder runs `mr install -y`, then
  `mr uninstall`.
- No test touches the real HOME or PATH. Each makes its own temporary HOME and removes it.

## Done (creator #3116)
WO-cli-install has landed, and Orc has run `mortar install -y` on this Mac and reported to creator. Orc installs from the
build make produces; a `--release` build needs Bob's word (product.md).

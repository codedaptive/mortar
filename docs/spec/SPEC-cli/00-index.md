# SPEC cli: index (Designer-Mortar, 2026-11-14)

Governed by: mission priority 1 and What it must match 4 (the agent surface), Done 4; feature list §1 (six verbs
and the rules that make them simple), §6 (two surfaces, output, exit codes, operation key). Crate `cli` is the
one binary, run as `mr` and also as `mortar` (S-133; SPEC-cli 01 "Names"); it depends on every crate and is the only place that joins siblings: it reads folder records,
holds locks, runs recover, takes snapshots and moves folders for join and land (S-16, S-23, S-25, S-45..S-47, S-49).
The cli holds no version-control logic of its own: each verb is a sequence of calls into the crates.
Settled calls: S-70..S-74.

| Order | File | Needs first |
|---|---|---|
| WO-cli-1 the shell: arguments, config, folder context, output, exit codes | 01-shell.md | nothing: can start now |
| WO-cli-2 save | 02-status-save-need.md | WO-cli-1 |
| WO-cli-2s status, need | 02-status-save-need.md | WO-cli-2; WO-join-6, WO-snapshot-7, WO-gitio-16 (path_kind) (S-84, S-90) |
| WO-cli-3 join, resolve | 03-join-resolve.md | WO-cli-1, WO-join-3 |
| WO-cli-4 undo | 04-undo.md | WO-cli-2 |
| WO-cli-5 folder and upkeep verbs | 05-folder-verbs.md | WO-cli-1 (attempts: WO-folders-6) |
| WO-cli-6 landing verbs | 06-landing-verbs.md | WO-cli-1 and each SPEC-land order as it lands |
| WO-cli-install: install, uninstall, --version (Bob #3116; S-174) | 07-install.md, 07-install-skill.md (the skill's words) | nothing: started 2026-11-18 |
| WO-cli-help: mr help, --help, -h (Bob, general.log:1824; S-175) | 08-help.md | nothing; touches the shell's dispatch as WO-cli-install does |

Tests (S-158): ZUT for argument parsing, output rendering, exit-code mapping and each verb's decision as data.
RIT (Nagatha, cli_rit; S-136): the built binary run as a child process against throwaway repositories.

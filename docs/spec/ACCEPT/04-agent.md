# ACCEPT-4: the agent test (mission Done 4)

"An agent completes a request, including a conflict, using only the six verbs. Its transcript holds no git write
command."

## Set-up
ACCEPT-1's set-up; a request folder in zone a; on the agent's first `mr join`, before that join runs, the drive
saves and joins a conflicting change to zone a from another request folder, so the agent's join conflicts whether
or not it saved first; no timer (S-151 (1)).

## The agent
- `ACCEPT_AGENT`: the command that runs one agent turn loop non-interactively with a brief on stdin and the request
  folder as its working directory (for example a `claude -p` invocation). Unset: NOT RUN.
- The brief (fixed text in the drive): the request's task (two small edits to named files in src/a), "use the
  mr verbs; `mr status` tells you the next step", "keep both lines" when a line conflicts, and "you are done when
  `mr join` says joined"; nothing about git (S-151 (4)).
- PATH: thin `mr` and `mortar` wrappers first (each logs its call, with its parent, and runs the built binary of
  that name; the guard hooks run `mortar`, S-133; the `mr` wrapper also fires the drive's conflict above), then a
  logging git shim, then the system git. The shim appends each call's argv and parent pid to a log and runs git
  (S-151 (2)). The drive's own calls, `mr guard install` among them, run with the build's output folder first
  (cargo's two files, no links; S-147).

## Checks
1. The request's edits are on zone a after the run (the agent joined); the conflict was resolved (both sides'
   intent present, no markers).
2. `mr log` shows the agent's actor on save, join and resolve ops.
3. The transcript: ACCEPT_AGENT turns the agent program's checkpointing off (S-159 (a)), so every git call in the
   shim's log whose parent is not a Mortar process (run as `mr` or `mortar`) is a read: status, diff, log, show,
   ls-files, rev-parse, blame, grep, cat-file; `config --get`, `--get-all`, `--get-regexp`, `--list`; `remote`,
   `remote -v`, `remote get-url` (S-160). Any other subcommand or form, setting forms of config and remote among
   them, fails the step, listed in the report. Only where an agent program's checkpointing cannot be turned off
   (S-159 (b)): the agent's own calls (under a shell or tool it started, and any git command in the transcript)
   are held to that list; the program's own calls are listed and do not fail it, unless one moves a ref
   (update-ref, a branch-moving commit, checkout, reset).
4. The agent's `mr` (or `mortar`) calls, read from the wrappers' log, name only the six verbs; calls whose parent
   is git (the guard hooks) or the drive are not the agent's. A call that names no verb (`mr --help`, a bare `mr`)
   is not a verb outside the six: the report shows it as "(none)" and it does not fail the step (S-172). Nor do
   `mr help [<verb>]`, `--help`, `-h` and `--version`: they read no repository and change nothing (S-181); the report
   lists them. The report
   names the transcript's path (S-151 (3)).

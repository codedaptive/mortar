# ACCEPT-4: the agent test (mission Done 4)

"An agent completes a request, including a conflict, using only the six verbs. Its transcript holds no git write
command."

## Set-up
ACCEPT-1's set-up; a request folder in zone a; on the agent's first `ccwuji join`, before that join runs, the drive
saves and joins a conflicting change to zone a from another request folder, so the agent's join conflicts whether
or not it saved first; no timer (S-151 (1)).

## The agent
- `ACCEPT_AGENT`: the command that runs one agent turn loop non-interactively with a brief on stdin and the request
  folder as its working directory (for example a `claude -p` invocation). Unset: NOT RUN.
- The brief (fixed text in the drive): the request's task (two small edits to named files in src/a), "use the ccwuji
  verbs; `ccwuji status` tells you the next step", "keep both lines" when a line conflicts, and "you are done when
  `ccwuji join` says joined"; nothing about git (S-151 (4)).
- PATH: a thin `ccwuji` wrapper first (it logs each call, with its parent, and runs the built binary; the guard
  hooks run it too; it also fires the drive's conflict above), then a
  logging git shim, then the system git. The shim appends each call's argv and parent pid to a log and runs git
  (S-151 (2)). The drive's own calls, `ccwuji guard install` among them, run with the build's output folder first
  (cargo's two files, no links; S-147).

## Checks
1. The request's edits are on zone a after the run (the agent joined); the conflict was resolved (both sides'
   intent present, no markers).
2. `ccwuji log` shows the agent's actor on save, join and resolve ops.
3. The transcript: ACCEPT_AGENT turns the agent program's checkpointing off (S-159 (a)), so every git call in the
   shim's log whose parent is not a Wuji process (run as `ccwuji`) is a read: status, diff, log, show,
   ls-files, rev-parse, blame, grep, cat-file; `config --get`, `--get-all`, `--get-regexp`, `--list`; `remote`,
   `remote -v`, `remote get-url` (S-160). Any other subcommand or form, setting forms of config and remote among
   them, fails the step, listed in the report. Only where an agent program's checkpointing cannot be turned off
   (S-159 (b)): the agent's own calls (under a shell or tool it started, and any git command in the transcript)
   are held to that list; the program's own calls are listed and do not fail it, unless one moves a ref
   (update-ref, a branch-moving commit, checkout, reset).
4. The agent's `ccwuji` calls, read from the wrapper's log, name only the six verbs; calls whose parent is git (the
   guard hooks) or the drive are not the agent's. A call that names no verb (`ccwuji --help`, a bare `ccwuji`) is not
   a verb outside the six: the report shows it as "(none)" and it does not fail the step (S-172). Nor do `ccwuji help
   [<verb>]`, `--help`, `-h` and `--version`: they read no repository and change nothing (S-181); the report lists
   them. The report names the transcript's path (S-151 (3)).

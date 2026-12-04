# ACCEPT: `make accept`, the mission's Done list (Designer-Mortar, 2026-11-16)

Governed by: mission Done (MISSION-mortar-2026-11-11.md lines 73-81: "`make accept` passes, and Bob reads its
report"), Build and test ("Acceptance | `make accept` (the Done list below, on throwaway repositories) | minutes"),
line 64 (throwaway repositories only; moot-sized runs only when Bob says). Feature list §1, §2, §4, §5, §6.

## What it is
- Kind (rule 11, S-158): validation. It runs the shipped binary after landing, never in the landing check.
- A black-box drive of the built binary, run as `ccwuji` (the hooks it installs run it by the same name), child
  processes only: it links no Wuji crate and calls no
  library function. Plain `git` is used only where a Done step needs someone other than Wuji (a direct
  `git update-ref` the guard must refuse, a push to origin from a second clone) and to read state.
- Every step makes its own throwaway repositories under a temp dir and removes them: a working repo, a bare
  repository as the remote `origin`, and a second clone of the remote for "someone else". Never a real team's repo.
- Every git the tests and the drive run gets `GIT_CONFIG_GLOBAL=/dev/null` and `GIT_CONFIG_NOSYSTEM=1`, so no
  global or system git config reaches it (land's finding: a global core.hooksPath leaks in): make exports both for
  every target, and the drive sets them again on the children it starts with a cleared environment.
- Kills use the testkit crate's PATH kill shim (`write_git_path_kill_shim`, at a ref update; first on the PATH of
  `ccwuji`, before the drive's own PATH) and `run_with_kill_gate`: a real SIGKILL of the Wuji process, reaped before
  the next command; no timers, no product hook, no Wuji environment variable.
- Each step asserts outcomes, never timing (rule 11).
- The steps' commands are shorthand: the drive passes `--actor` wherever the cli requires it, and reads outcomes
  by the code's own names (`origin-moved`, `after-published`, rereview's diff in `lines`, the op log's `reason`),
  saying so in the report where the text here words them otherwise (S-151 (5)).

## Where it lives, how it runs
- The drive is the binary's black-box test: `crates/cli/tests/accept/` (one file per Done step, below), each case
  `#[ignore = "acceptance: make accept"]` so no ZUT, ZIT or RIT run picks it up. It is neither a ZIT nor a RIT:
  it is acceptance, run only by `make accept`.
- `make accept` (root Makefile, Orc's): builds the binary, runs `cargo test -p cli --test accept -- --ignored
  --test-threads=1`, and writes the report. Then it makes the Windows run and the Linux run at the checkout's HEAD
  and adds the lines `windows: Windows run green at the commit <commit>: PASS` and `linux: Linux run green at the
  commit <commit>: PASS`, each FAIL or NOT RUN in place of PASS, with their exit rule (SPEC-platforms, "make
  accept"). Those two runs are on gammaAI, an extra check: a NOT RUN there changes no exit code (ADR 0042).
- The report: plain text, one block per Done step: PASS / FAIL / NOT RUN, then per check one line (what was done,
  what was seen), and for step 3 the op log lines of the killed op and its repeat. Written to
  `$ACCEPT_REPORT` (`make accept` always sets it; unset, the drive falls back to
  `$CARGO_TARGET_DIR/accept/report.txt`) and printed. The drive exits 0 only when every step that ran passed.
- Steps 1-3 always run. Step 4 runs when `ACCEPT_AGENT` names an agent command; step 5 only when Bob says
  (`ACCEPT_MOOT_COPY`). Unset: the step's block reads NOT RUN with the variable to set. Done is a report Bob reads
  with 1-4 PASS (and 5 when he asks for it).

## Orders
| Order | File | Needs first (verbs the drive calls) |
|---|---|---|
| ACCEPT-0 the drive's shell: temp repos, bare remote, second clone, `ccwuji` runner, report writer; Makefile target | 00-index.md | nothing |
| ACCEPT-1 the flow | 01-flow.md | WO-cli-5 folder verbs; WO-cli-6 squash, would-merge, rereview, land, back-out, publish, after-publish |
| ACCEPT-2 the guard | 02-guard.md | WO-cli-6 guard install |
| ACCEPT-3 nothing lost, nothing twice | 03-kill.md | ACCEPT-1's verbs; `ccwuji log` (built) |
| ACCEPT-4 the agent test | 04-agent.md | WO-cli-4 undo; the six verbs |
| ACCEPT-5 disk | 05-disk.md | `ccwuji disk`, `ccwuji snapshot` (WO-cli-5); Bob's word |

Every verb the Done list needs is on main (WO-cli-4, -5 and -6 published by 2026-11-17); Steps 0-4 pass on main
eabaf943. Step 5's drive is WO-cli-accept-5.

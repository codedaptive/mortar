# 0024: Wuji step 3, Windows run for real and Linux type-checked

- Date: 2026-12-01
- Decided by: Bob, in PLAN-finish-wuji step 3. That covers the run on gammaAI with copies of Jin's and Tao's
  scripts, the whole suite passing there, each kept `cfg(unix)` gate listed with one reason in its squash message
  for Kong, "Windows run green at the commit" in `make accept`, Linux by a type-check only, and Windows build output
  by a plain copy with no refusal. Designer-Mortar decided the rest, as listed under Why, for Orc #6961, before the
  step's orders go out.
- Spec changed:
  - SPEC-platforms, new: what runs where; the Windows run (`scripts/windows_run.sh`, `make windows-run`); the
    `make accept` line and its exit rule; Linux's `make check-cross`; platform gates; what differs on Windows; the
    orders; Done.
  - SPEC-folders WO-folders-3: on Windows the build dir is copied, outcome `Copied`; Linux as before.
  - SPEC-snapshot (the formatter's timeout) and SPEC-land 07 (a bisect probe's timeout): on Windows only the
    command's own process is killed.
  - SPEC-cli 07: install and uninstall are refused on Windows.
  - SPEC-land 06: the guard's hook scripts on Windows.
  - ACCEPT 00-index: `make accept` adds the Windows line.
  - SPEC-oplog WO-oplog-3 (added the same day, Orc #6980 from oplog #6978): how a lock holder's pid is probed on
    each platform, with `tasklist` on Windows.

## Why
- **Bob's plan names the step's proof**, so the spec states it once, before the orders, as each crate needs it.
- **`copied` is a new outcome.** A plain copy is not shared, and calling it `shared` would claim it costs no disk.
  A symlink inside the dir is left out, never followed: following one could copy files from outside the folder. A
  copy that fails part way removes what it made, or the repeat would find half a dir and keep it.
- **Linux build output is unchanged.** The plan names Windows only. On Linux every clone is still refused.
- **Install is refused on Windows.** It writes a symlink and Unix file modes. Its Windows form (the binary's name,
  folder and PATH) is a design for Bob, as Tao's was. Refusing writes nothing and says why. Its tests are gated off
  Windows with that reason.
- **A timeout on Windows kills only the command's own process.** This is the code as built
  (`crates/snapshot/src/kill_process_group.rs:9-11`). Windows has no process group.
- **The Windows run sets the git isolation itself.** `make` sets it for every test (Makefile:4-10). The run calls
  cargo directly, and git for Windows' system config would otherwise reach the throwaway repositories.
- **A Windows run not made exits 3.** The Windows line is always asked for, so a run not made has not passed. Steps 4
  and 5 of the drive are run on request and keep their own rule.
- **A lock holder's pid is probed with `tasklist` on Windows.** The probe runs `kill -0`
  (`crates/oplog/src/locks/kill_pid_probe.rs:16`). Windows has no `kill`, so every holder read alive and a dead
  holder's lock was never taken over, which is less than "Stale: taken over" says. `tasklist` comes with every
  Windows and adds no dependency. Its PID field is read because its messages are translated. The lean to alive on
  any doubt is kept.
- **A gate's reason names what the platform lacks.** Kong can then tell a gate kept for a cause from one kept for
  convenience.
- **Not chosen:**
  - The acceptance drive on Windows: its kill steps are signals from sh shims, and Jin's and Tao's Windows runs are
    the unit and integration groups.
  - `make check-cross` in the landing check: that is process, not product. Orc runs it before each Windows run.

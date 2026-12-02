# 0029: Wuji step 3, a Linux run under WSL and a job object for a timeout on Windows

- Date: 2026-12-01
- Decided by: Bob, through creator (#7627, marked required): "every Unix-only call gets its Windows form, the full
  suite passes on gammaAI Windows and under its WSL Linux", and the README stops saying "Not for Windows" now.
  Designer-Mortar decided how, as listed under Why.
- Spec changed:
  - SPEC-platforms: Linux is proved by a run of the unit and integration groups inside gammaAI's WSL
    (`make linux-run`), not by the type-check alone; `make accept` adds a `linux:` line after the `windows:` line,
    with one exit rule for both; `make check-cross` stays as the quick check on the Mac; the orders take Linux
    failures and the WSL distro's setup; Done needs both lines PASS; the README's wording until then and after.
  - SPEC-platforms On Windows 3, SPEC-snapshot WO-snapshot-4 and SPEC-land 07: on Windows a timed command (the
    formatter, a bisect probe) runs in a job object of its own, and past the timeout the whole job is ended.
  - ACCEPT 00-index: `make accept` adds both lines.
- This replaces ADR 0024's "Linux by a type-check only" and "a timeout on Windows kills only the command's own
  process".

## Why
- **Bob named the platforms.** The plan had said "Linux needs a type-check only". Bob's word now asks for the suite
  to pass under WSL Linux, so the type-check stops being the proof and becomes the quick check before a run.
- **WSL on gammaAI, not another machine.** Bob named it. It has Ubuntu-24.04 (`wsl -l -v`, 2026-12-01), so no new
  host is needed, and the run reuses the Windows run's ssh login, push and clean-up.
- **The clone lives in the distro's own file system.** Under `/mnt/c` a Windows drive keeps Windows' file semantics:
  no exec bit, and names that differ only in case are one file. A run there would prove Windows again, not Linux.
- **The same groups as the Windows run.** The validation group and the acceptance drive stay on the Mac, as Jin's
  and Tao's do, and as ADR 0024 read the plan's "whole suite". Bob's "full suite" is read the same way.
- **A setup gap in the distro is the machine's, not the code's.** On 2026-12-01 the distro's git was 2.43.0, under
  Wuji's 2.46.0 floor, so every verb there refuses before it starts. That is kind (c): reported to creator, not
  gated. Its Rust was 1.95.0, the Mac's.
- **A job object is Windows' process group.** On Unix the timed command leads its own process group and the group
  is killed, so nothing it started outlives the limit. On Windows only the command itself was killed
  (`crates/snapshot/src/kill_process_group.rs`), so a process it started could still write into the snapshot after
  the limit. A job object made with kill-on-close holds the command and every process it starts, and
  TerminateJobObject ends them all at once. This is the form Jin's `procio` uses (`Job::start`, `Job::terminate`).
  It needs `windows-sys`'s job-object and threading features in the root `Cargo.toml` (orc's).
- **Not decided here:**
  - Install's Windows form (the binary's folder and PATH) stays refused, exit 3. Install is a design held for Bob,
    as Tao's is, and is asked of him.
  - Linux build output stays as it is: every clone is Refused, since clonefile(2) is macOS only.

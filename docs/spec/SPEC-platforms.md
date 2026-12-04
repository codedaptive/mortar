# SPEC platforms: macOS, Windows, Linux (Designer-Mortar, 2026-12-01)

Governed by: PLAN-finish-wuji step 3 ("a real Windows run"), CHARTER-wuji "What it needs" (git, on macOS, Linux or
Windows), and Bob's word of 2026-12-01 that the suite passes on gammaAI's Windows and under its WSL Linux (ADR
0029). Wuji is built and tested on macOS. Step 3 runs it for real on Windows and on Linux (ADR 0024, ADR 0029).
Bob, 2026-12-02 (creator #8177): gammaAI is down until Monday and nothing waits for it; the Windows and Linux proofs
come from GitHub Actions and the Linux VM on omega, and gammaAI's runs are an extra check (ADR 0042).

## What runs where
| Platform | Proof | Where |
|---|---|---|
| macOS | every test group, and `make accept` | this Mac, as before |
| Windows | the unit and integration groups pass at the commit: CI's windows-latest job, below | GitHub Actions (`.github/workflows/ci.yml`) |
| Linux | the unit and integration groups pass at the commit: CI's ubuntu-latest job, and the whole suite on omega's Linux VM, below | GitHub Actions; omega (`limactl shell linux`) |
| Windows, Linux (extra) | the Windows run and the Linux run, below, when gammaAI answers | gammaAI (`ssh gammaAI`: PowerShell, the MSVC toolchain, git, `gh` logged in); its WSL (`wsl -d Ubuntu-24.04`) |

## The proofs: CI and omega
- CI (`.github/workflows/ci.yml`, orc's) runs the unit and integration groups on ubuntu-latest, macos-latest and
  windows-latest on every push to develop and main: the same cargo command as the Windows run, below, with the
  same git isolation. A commit's proof is one CI run at that commit with all three jobs green (`gh run list`,
  `gh run view`).
- omega's Linux VM runs the whole suite (`cargo test`) at the commit on real hardware, beside CI's Linux job.
- The README's platforms line rests on CI.

Wuji runs on macOS 10.13 or later: free disk asks the volume's available capacity for important usage, which macOS
has from 10.13 (SPEC-folders WO-folders-1, ADR 0035). Nothing older is built for or tested.

The validation group and the acceptance drive run on the Mac only, as Jin's and Tao's do: the Windows run and the
Linux run are the suite. `make check-cross` type-checks both on the Mac first, in seconds.

## The Windows run: `scripts/windows_run.sh`, `make windows-run`
Copied from Jin's `scripts/windows_run.sh` and Tao's `make windows-run`. Both files are orc's, as the Makefile and
`scripts/` are (product.md, the orchestrator's walls).
- `make windows-run [COMMIT=<rev>]` runs `sh scripts/windows_run.sh <rev>` (default `develop`). Settings:
  `WINDOWS_HOST` (default `gammaAI`) and `WUJI_REPO` (default this checkout). Below, `<short>` is the commit's first
  12 hex digits.
- It pushes the commit to origin as a throwaway branch `ci/<short>`, from a throwaway bare repository that borrows
  this one's objects, so nothing is written in the shared repository. The branch is deleted after the run, also
  when the run fails.
- On the machine it clones that commit into `<home>\wuji-ci\<short>\`, under the home of the user ssh logs in as.
  cargo's home is inside that folder, and `CARGO_NET_GIT_FETCH_WITH_CLI=true`, so cargo fetches ccvcslib at its
  pinned tag through the git CLI, which has the machine's GitHub login.
- It runs `cargo test --workspace --locked --lib --bins --test <t>... --no-fail-fast`, naming every test target except
  `validation`. That is the unit and integration groups, as `scripts/test_one.sh` draws them.
- It runs them with the git isolation that `make` gives every test (Makefile:4-10): `GIT_CONFIG_GLOBAL` names an
  empty config, `GIT_CONFIG_NOSYSTEM=1`, and no `GIT_AUTHOR_*` or `GIT_COMMITTER_*` variable is set. Without it, git
  for Windows' system config (the installer's `core.autocrlf`, among others) would reach the throwaway repositories.
- It brings the output and the exit code back into `target/windows-run/<short>/out/`, prints the names of the failing
  tests, and deletes the folder on the machine. Nothing else there is touched.
- Exit 0 when the tests pass; 1 when a test fails there; 2 when the run could not be made: no machine, no push, a
  setup step on the machine that failed (`git init`, `git fetch`, `git checkout` or `cargo fetch`; the line names the
  step and its output file), or no result back.

## The Linux run: `make linux-run`
The same run as the Windows run, made inside gammaAI's WSL. Its files are orc's, as the Windows run's are; whether
it shares `scripts/windows_run.sh` or has its own script is orc's choice. It differs only in these points:
- `make linux-run [COMMIT=<rev>]` (default `develop`). Settings: `WINDOWS_HOST` and `WUJI_REPO` as for the Windows
  run, and `WSL_DISTRO` (default `Ubuntu-24.04`).
- From the ssh login, every step on the machine runs in Linux through `wsl -d <distro> --`, with the POSIX shell.
- It clones the commit into `~/wuji-ci/<short>/` in the distro's own Linux file system, never under `/mnt/c`: a
  Windows drive seen from WSL keeps Windows' file semantics (no exec bit, names that differ only in case are one),
  so a run there would not prove Linux. cargo's home is inside that folder.
- git and cargo inside the distro must reach GitHub to fetch ccvcslib at its pinned tag. That login, git at or above
  the 2.46.0 floor, and the Rust toolchain in the distro are the machine's setup. A gap there is kind (c), below.
- The same tests, the same git isolation and the same exit codes as the Windows run. Output comes back into
  `target/linux-run/<short>/out/`, and the folder in the distro is deleted after the run.

## `make accept`: "Windows run green" and "Linux run green at the commit"
- These two lines are gammaAI's extra check (ADR 0042). A FAIL there is a finding, fixed forward in the owning
  zone; it reopens no step.
- After the drive, `make accept` makes the Windows run and then the Linux run at HEAD of the checkout it runs in.
  It adds two last lines to the report, one per run, `windows:` first:
  - `windows: Windows run green at the commit <commit>: PASS`;
  - `linux: Linux run green at the commit <commit>: PASS`;
  - in place of PASS, `FAIL (tests failed there: target/<run>/<short>/out/cargo-test.txt)`, where `<run>` is
    `windows-run` or `linux-run`;
  - in place of PASS, `NOT RUN (<why>)`: the run could not be made, or the checkout holds changes that HEAD does not
    (the machine clones the commit, not the folder).
- Exit: the drive's code when the drive failed; else 1 when either line is FAIL; else 0. Both lines are always
  asked for and a run not made has not passed, but a NOT RUN changes no exit code, as in the drive's own steps 4
  and 5 (ACCEPT 00-index): gammaAI is an extra check, and its absence holds nothing (ADR 0042).

## The type-check: `make check-cross`
- `make check-cross` runs `cargo check --workspace --all-targets --target <t>` for `x86_64-unknown-linux-gnu` and
  `x86_64-pc-windows-msvc`, as Tao's target does. Each target's standard library must be installed (`rustup target
  add <t>`); both are on this Mac. It is orc's, as `make windows-run` is.
- It finds a compile error on the Mac in seconds, before a push. CI and omega are the proof.
- Orc runs it before each run and at the step's Done commit. It is not a landing check.

## Platform gates
- When a crate's step 3 work is squashed, every platform gate still in that crate is listed in the squash message,
  one line each: its file:line and one reason. That covers `cfg(unix)`, `cfg(not(windows))` and
  `cfg(target_os = ...)`, on tests and on product code, and gates that were there before step 3. Kong reads the list
  (the plan).
- A reason names what the gated code needs that the other platform lacks. Examples: a signal or a process group; an
  exec bit; a symlink (Windows makes one only in Developer Mode or with admin rights); a path that is not Unicode;
  clonefile(2). "It fails on Windows" is not a reason.
- A test that can be made portable is made portable. A gate is for what a platform lacks.
- A gate in product code that makes a verb do less on a platform than its spec says is a question for the designer
  before its squash. The answer goes in "On Windows", below, and in that verb's own spec.

## On Windows
Where Wuji does something different on Windows, the spec of each verb says so too:
1. **Build output** (SPEC-folders WO-folders-3): copied, outcome `copied`, since Windows has no clonefile.
2. **Install and uninstall** (SPEC-cli 07): `ccwuji.exe` in `%USERPROFILE%\.local\bin`, the same folders under the
   home folder as on Unix, no file mode set and no PATH edited; a running `ccwuji.exe` is moved aside to be
   uninstalled. "The home folder" and "Install and uninstall on Windows", below.
3. **The formatter's and a bisect probe's time limit** (SPEC-snapshot, SPEC-land 07): there is no process group,
   so the command starts in a job object of its own, made with kill-on-close, and every process it starts joins
   that job. Past the timeout the whole job is ended at once (TerminateJobObject, through `windows-sys`); Windows
   has no gentler signal to send first. Nothing the command started outlives the limit, as on Unix. This is Jin's
   form (Jin's `procio`, `Job`).
4. **The guard's hooks** (SPEC-land 06): the same scripts, which begin `#!/bin/sh`. git for Windows runs such a hook
   with its own sh, and that sh finds `ccwuji.exe` by the bare name. No exec bit is set or read.
5. **A program on PATH** (cli `first_on_path`, for `ccwuji install` and `ccwuji guard install`): it is found as cmd
   and PowerShell find a bare name. In each PATH entry in order, the name is tried with each of `PATHEXT`'s
   extensions, in PATHEXT's order; when `PATHEXT` is unset or lists none, that list is `.COM;.EXE;.BAT;.CMD`. A name
   that already ends in one of those extensions, in any case, is tried as given instead. A name that ends in none of
   them is never matched as given, since cmd adds an extension to it. Any regular file counts: there is no exec bit to
   read. This is Tao's rule for the same lookup (Tao's SPEC-procio, `which`).
6. **A lock's holder** (SPEC-oplog WO-oplog-3): Windows has no `kill`, so whether the holder's pid is alive is asked
   with `tasklist`, reading the PID field of its CSV rows. A dead holder on this host is taken over, as on Unix, and
   a probe that cannot run answers alive.
7. **The op log's folder** (SPEC-oplog WO-oplog-1): each append syncs the log file only. std's open of a folder is
   refused on Windows (Access denied), and NTFS journals a folder's entries itself.
8. **Free disk** (SPEC-folders WO-folders-1): asked of the system with GetDiskFreeSpaceExW, the bytes free to the
   caller, through `windows-sys`. No platform runs `df` (SPEC-folders WO-folders-1, ADR 0035).
9. **Where a repository sits** (SPEC-gitio, Step 3): a repository and its folders sit on a drive letter or a UNC
   share. A canonical path is handed to git without its verbatim prefix (`\\?\C:\x` is given as `C:\x`, and
   `\\?\UNC\server\share\x` as `\\server\share\x`). A volume with no drive letter, which canonicalizes to
   `\\?\Volume{GUID}\...`, is passed to git unchanged; Wuji does not refuse it, and git's own error stands.
10. **Folder paths Wuji prints** (SPEC-gitio, Step 3): each folder path gitio reads from git (the top of a folder,
    its git dir, the store, a folder in the worktree list, the hooks folder) is answered in Windows' own form, a
    backslash for each forward slash. A path inside the repository keeps git's forward slash, a remote URL stays as
    git gives it, and core.hooksPath as written stays as written.
11. **A core.hooksPath starting with a slash** (SPEC-land 06): `/x` or `\x` names one folder (the top of the current
    drive, or under Git for Windows' install), as git reads it, so it passes the guard check. A drive-relative value
    such as `C:x` is refused, as any value that is not plainly one folder is.

## The home folder
- macOS and Linux: `HOME`, as before. Windows: `USERPROFILE`. `HOME` is not read on Windows.
- Where another spec says `HOME`, `$HOME` or `~` for a place Wuji reads or writes (SPEC-cli 07 install and
  uninstall, SPEC-cli 01 the tokens-saved record's fallback folders), it means this folder. The rules for `HOME`
  hold for it unchanged; messages name the variable read (on Windows, `USERPROFILE is not set`).
- The XDG variables keep their rule on every platform (SPEC-cli 01): set to an absolute path, they are used; else
  the folder under the home folder is.
- A test that runs install, uninstall or the tokens-saved record sets this variable to a folder it made: `HOME` on
  Unix, `USERPROFILE` on Windows. No test reads or writes the real one.

## Install and uninstall on Windows (SPEC-cli 07)
The program is `ccwuji` on every platform; on Windows its file is `ccwuji.exe`, which Windows starts by the name
`ccwuji`. The folders are the same under the home folder on every platform:

| What | macOS, Linux | Windows |
|---|---|---|
| the binary install places | `~/.local/bin/ccwuji` | `%USERPROFILE%\.local\bin\ccwuji.exe` |
| state: install's record, the tokens-saved record | `~/.local/state/ccwuji/` | `%USERPROFILE%\.local\state\ccwuji\` |
| config: the tokens-saved record's | `~/.config/ccwuji/` | `%USERPROFILE%\.config\ccwuji\` |
| a harness's skill | `~/.claude/skills/ccwuji/SKILL.md`, and the same under `.agents` and `.cursor` | `%USERPROFILE%\.claude\skills\ccwuji\SKILL.md`, and the same under `.agents` and `.cursor` |

- **Placement** copies the running binary to `<home>\.local\bin\ccwuji.exe` through a temporary file beside it, as
  on Unix. No file mode is set: Windows starts a program by its extension.
- **Package-manager prefixes:** none on Windows; `/opt/homebrew` and `/usr/local` are Unix folders. `--no-place`
  skips placement there as anywhere.
- **The placed binary itself:** running the placed `ccwuji.exe` copies nothing, as on Unix. The running binary and
  the placed file are compared by their canonical paths, both in std's `\\?\` form.
- **The PATH note** (`<home>\.local\bin` not on PATH) matches PATH's entries ignoring case and a trailing
  separator, since Windows folder names ignore case. Install never edits PATH, the registry or a shell profile, on
  any platform. The guard's hooks find `ccwuji.exe` through PATH (On Windows 4), so the `next:` line is the same.
- **A placed `ccwuji.exe` that another ccwuji is running from** cannot be replaced on Windows. Install then fails
  as a failed write fails (exit 5): it names the file, and the record is unchanged.
- **Uninstall** removes the placed `ccwuji.exe` even when it is the program running, the usual case, since
  `ccwuji uninstall` is found on PATH.
  - When Windows refuses to delete it because it is running, uninstall first renames it into the system's
    temporary folder (`std::env::temp_dir()`) as `ccwuji-uninstalled-<pid>-<n>.exe`; Windows renames a running
    program's file where it will not delete it. Then it goes on as on Unix.
  - Its line for that file reads `moved <binary> to <temporary file>: Windows does not delete a running program;
    delete it once this run ends`. In `--json` that item is `{action: "moved", path: <binary>, to: <temporary
    file>, note: <the text after the colon>}` (cli #7774). A Windows-only test runs uninstall from the placed
    `ccwuji.exe` and finds nothing at its path, no record, and the temporary file named.
  - When that rename fails too (the temporary folder on another drive), the removal has failed as any removal
    fails (exit 5): the record stays. Its line reads `cannot remove <binary>: <error>; cannot move it into
    <temporary folder>: <error>`, each error as Windows gave it, and the `next:` line says to run
    `ccwuji uninstall` from a copy of `ccwuji.exe` outside `<home>\.local\bin`.
- This is Tao's form for `cctao.exe` (Tao's SPEC-platforms and ADR 0010), so the tools install alike.

## Orders
- Orc runs `make check-cross`, then the first Windows run and the first Linux run at develop. He cuts one order per
  crate from what fails, sorted into three kinds, as Tao's step 3 did:
  - (a) a test that assumes macOS or Unix: made portable, or gated with its reason;
  - (b) product behaviour wrong on Windows or Linux: fixed to this spec, with a test that shows it there;
  - (c) something missing on gammaAI or in its WSL distro (a tool, a login, or a git under the 2.46.0 floor): listed
    in the step report and sent to creator as the machine's setup, not gated.
- The orders land as one batch (global rule 13). Both runs are then made again at the batch's commit.

## Done
- At one develop commit: one CI run with its windows-latest, ubuntu-latest and macos-latest jobs green, omega's
  whole suite passing, and `make check-cross` clean (ADR 0042). Every step 3 squash
  message carries its gate list, and Kong has cleared each squash. Install's and uninstall's tests run in both runs.
  The only cases kept off Windows are those that force a failure with a read-only folder (Windows does not enforce
  it on folders) or plant a symlink (Developer Mode or admin only), each gated with that reason (cli #7774).
- Met at develop 67859c1b (2026-12-03): CI run 47202123600 green on all three, omega's suite exit 0, check-cross
  clean (Orc-Mortar #8840, #8847). When gammaAI answers, `make accept`'s two lines run once there.
- Until then the README says Windows support is in progress (Bob, 2026-12-01). After it, the README lists macOS,
  Linux and Windows, and its "never a byte copy" for `ccwuji folder request` says what Windows does (orc's docs on
  develop; the Backporter's on the public repository).

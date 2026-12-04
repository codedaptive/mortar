# SPEC platforms: macOS, Windows, Linux (Designer-Mortar, 2026-12-01)

Governed by: PLAN-finish-wuji step 3, CHARTER-wuji "What it needs" (git, on macOS, Linux or Windows), and Bob's word
of 2026-12-03 (creator #8901, standing): Wuji is portable by design and nothing blocks on proving it on Windows or
Linux. "It is possible to write code that works on Windows without a Windows box ... design good code, design good
tests, be smart and the code will work." Wuji is built and tested on macOS (ADR 0024, ADR 0029, ADR 0045).

## What runs where
| Platform | Proof | Where |
|---|---|---|
| macOS | every test group, and `make accept` | this Mac, as before |
| Windows | portable by design (below, "Portable by design"), and `make check-cross` | this Mac |
| Linux | portable by design, and `make check-cross` | this Mac |

No test run is made on Windows or Linux, and none is waited for: no GitHub Actions run, no run on gammaAI or in its
WSL, and no run on omega's Linux VM (ADR 0045). A defect found on either platform is a finding, fixed forward in the
owning zone.

Wuji runs on macOS 10.13 or later: free disk asks the volume's available capacity for important usage, which macOS
has from 10.13 (SPEC-folders WO-folders-1, ADR 0035). Nothing older is built for or tested.

## Portable by design
- Every call that exists only on Unix has its Windows form, chosen in the spec ("On Windows", below) and built with
  it. Code that leans on a Unix-only behaviour without one is a finding in review, as any spec gap is.
- Tests are written to hold on every platform: paths built with `Path`, never by joining strings with `/`; no exec
  bit, symlink, signal or process group assumed without the gate and reason of "Platform gates", below; line endings
  as committed; git isolated as `make` isolates it (an empty global config, no system config, no author or committer
  variables).

## The type-check: `make check-cross`
- `make check-cross` runs `cargo check --workspace --all-targets --target <t>` for `x86_64-unknown-linux-gnu` and
  `x86_64-pc-windows-msvc`, as Tao's target does. Each target's standard library must be installed (`rustup target
  add <t>`); both are on this Mac. It is orc's.
- It finds a compile error for either platform on the Mac in seconds. It is not a landing check.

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

## Step 3
- Step 3 is done: at develop 67859c1b (2026-12-03) the unit and integration groups were green on Windows, Linux and
  macOS, `make check-cross` was clean, every step 3 squash carried its gate list and Kong cleared each (ADR 0042).
  The only cases kept off Windows are those that force a failure with a read-only folder (Windows does not enforce
  it on folders) or plant a symlink (Developer Mode or admin only), each gated with that reason (cli #7774).
- The README lists macOS, Linux and Windows, and its "never a byte copy" for `ccwuji folder request` says what
  Windows does (orc's docs on develop; the Backporter's on the public repository).

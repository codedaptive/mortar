# 0030: ccwuji install on Windows, the home folder, and two gitio path lines

- Date: 2026-12-02
- Decided by: Designer-Mortar, on creator #7704 (2026-12-02): install on Windows does not wait for Bob; the designer
  settles it with an ADR, taking Tao's places for `cctao.exe` (Tao's SPEC-platforms and ADR 0010, tao #4975) unless
  Wuji has a reason to differ. Bob's word through creator #7627 stands behind it: every Unix-only call gets its
  Windows form. Written for Bob's review on his return. The two gitio lines are gitio's wave 3 as built (squash
  ryzorlps, Orc #7692).
- Spec changed:
  - SPEC-platforms: On Windows 2 gives install's Windows form; new sections "The home folder" and "Install and
    uninstall on Windows"; Done has install's and uninstall's tests run on Windows with no gate.
  - SPEC-cli 07: the Windows paragraph, which refused install and held its design, now points at SPEC-platforms.
  - SPEC-cli 01: the tokens-saved record's fallback folders sit under the home folder, `USERPROFILE` on Windows.
  - SPEC-gitio Step 3: a path that is not valid UTF-8 is answered unchanged; a worktree's `prunable` is judged on the
    path git printed.
- This replaces ADR 0024's "Install is refused on Windows" and ADR 0029's "Not decided here" on install.

## Why
- **Tao's places, with no reason to differ.** One user installs ccwuji, ccjin and cctao side by side; one layout
  across the tools keeps one set of docs and one PATH entry. Wuji's install already builds every path from one home
  folder, as Tao's does.
- **`ccwuji.exe`.** Windows starts a program by its bare name only when its file has an extension PATHEXT lists, and
  cargo builds `ccwuji.exe`. The program keeps one name (ADR 0027).
- **USERPROFILE, never HOME, on Windows.** PowerShell and cmd set no HOME; Git Bash sets one that can name another
  folder, so reading HOME would give one user two state folders by shell. cargo's `home` crate takes USERPROFILE on
  Windows for the same reason. The harness folders (`.claude`, `.agents`, `.cursor`) sit in the profile folder.
- **The XDG variables keep their rule.** SPEC-cli 01 already reads them when they are absolute, and codeteam-jj's
  deck finds `savings.jsonl` through them. Only the fallback's home changes.
- **No file mode, no PATH edit.** Windows has no exec bit. A change to the user's PATH in the registry would reach
  every program that user starts; on Unix install edits no shell profile either.
- **The PATH note ignores case.** Windows folder names ignore case, so `C:\users\bob\.local\bin\` on PATH is the
  same folder, and calling it missing would be false.
- **Uninstall moves a running `ccwuji.exe` aside.** `ccwuji uninstall` is found on PATH, so the file it removes is
  nearly always the program running. Windows will not delete a running program's file but will rename it. Without
  this, uninstall would fail on Windows almost every time.
- **A replace that Windows refuses is exit 5.** The file is in use: the write failed, nothing was half done, and a
  repeat once the other run ends is safe, which is what exit 5 says (SPEC-cli 01).
- **The two gitio lines** say what gitio built: a path git printed that is not valid UTF-8 has no character to
  convert safely; `prunable` reads the folder git recorded, and converting first could judge another spelling.

## Not chosen
- **Windows' own app folders** (`%LOCALAPPDATA%\Programs\ccwuji\ccwuji.exe`, config in `%APPDATA%`): a second layout
  in the code, the docs and the tests, and unlike Tao's.
- **HOME when set, else USERPROFILE, as git does:** one user could get two state folders, by shell.
- **Keeping install refused on Windows** (ADR 0024): Bob's word is that every Unix-only call gets its Windows form.
- **A helper process that deletes the binary after uninstall exits,** as rustup does: cli starts no such program.

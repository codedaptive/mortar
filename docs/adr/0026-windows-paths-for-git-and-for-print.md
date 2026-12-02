# 0026: Windows: paths handed to git, folder paths answered, a hooksPath starting with a slash

- Date: 2026-12-01
- Decided by: Designer-Mortar, for Orc #7239 (from Kong's review of gitio squash wmxvoxzq) and Orc #7326 (from the
  second Windows run, develop 2a2f7ceb, 105 failures). Bob was away; this sits inside PLAN-finish-wuji step 3 ("the
  whole suite passes there").
- Spec changed:
  - SPEC-gitio: a new section, "Step 3: paths on Windows": `git_path` as built, every canonical path through it,
    and folder paths answered in Windows' own form.
  - SPEC-platforms "On Windows": items 9, 10 and 11.
  - SPEC-land 06: a core.hooksPath starting with `/` or `\` passes the guard check on Windows.
  - SPEC-folders WO-folders-3: "a symlink" in the Windows copy now reads "a link (a symlink, a junction or any other
    reparse point)", as `is_link` treats them (`crates/folders/src/build_output/is_link.rs:8`). Wording only.

## Why
- **`git_path` and the verbatim prefix.** std's canonicalize answers `\\?\` paths on Windows, and git refuses them
  (about 200 failures in the first run). gitio strips the prefix from a drive path and a UNC path
  (`crates/gitio/src/git_path.rs:10`). A `\\?\Volume{GUID}\` path has no shorter form git is known to accept, so it
  is passed through and git's error stands; a Wuji refusal there would be new behaviour for a case no team has.
- **Folder paths in Windows' form.** git prints folder paths with forward slashes (`--show-toplevel` and the rest),
  so Wuji's output mixed `C:/a/b\c` (57 failures in the second run). `common_dir` already answers through
  canonicalize, so the folder answers are made to match it. Paths inside the repository stay as git writes them,
  since they name tree entries, not files on this machine.
- **A hooksPath starting with a slash.** SPEC-land 06 asks whether git resolves the value against each worktree's
  top. On Windows `Path::is_absolute` is false for `/x` and `\x` (`crates/land/src/guard/decide_hooks_path.rs:15`),
  yet git takes a leading separator as one folder, not per worktree. A drive-relative `C:x` is left refused: it is
  not plainly one folder, and refusing is the side that leaves no worktree unguarded.
- **Not chosen:** refusing a volume path before git, a refusal naming the next step (new behaviour; whether Wuji
  should refuse it is left for Bob); converting every path gitio answers, repository paths included (they would no
  longer match git's tree entries).

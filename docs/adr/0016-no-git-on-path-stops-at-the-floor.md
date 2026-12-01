# 0016: no git on an absolute PATH entry stops at the git floor

- Date: 2026-11-30
- Decided by: Designer-Mortar, on cli's round-2 squash (cli #6567; WO-cli-onto-new-forms G4).
- Spec changed: SPEC-cli 01.
  - Arguments: `mr guard install`'s "No `mr` on PATH" case no longer names an unset PATH. A PATH with no git on an
    absolute entry never reaches the `mr` check.
  - Folder context: the git floor check also refuses when there is no git to run, exit 3. The text says no git
    could be run from an absolute PATH entry. The next step is to install git 2.46 or newer, or to put its folder on
    PATH as an absolute path.

## Why
- **Step 2 changed where git is found.** Before step 2, gitio started `git` by name. The system's own lookup then
  found it through an empty PATH entry (the current folder) or, with PATH unset, through the system's default
  folders. ccvcslib runs only the first `git` file on an absolute PATH entry (its `git_program.rs`, SPEC-gitio).
  With PATH unset or empty there is none, so every git question answers Unavailable, which gitio gives as "git could
  not be run". The floor check runs before `mr guard install` (SPEC-cli 01, Folder context), so the install stops
  at exit 3. SPEC-cli 01 still promised exit 0 there, and the two spec lines contradicted each other. cli's
  `guard_runs/guard_path.rs` rows for an empty and an unset PATH failed on it.
- **The floor's answer stands; the old promise goes.** `mr guard install` needs git: it reads the common folder and
  the hooks folder, and writes the hooks there. Keeping exit 0 would mean finding git somewhere other than PATH's
  absolute entries, and SPEC-gitio removed `Git.program`. ccvcslib skips empty and relative entries on purpose, as
  its `src/git_program.rs:3-5` says: through them, a program named `git` in the folder being read, often inside the
  repository, would run. So
  the floor's refusal is the right answer, and it is the one every other verb already gives.
- **The text names where Mortar looks.** "install git 2.46 or newer" is the wrong step when git is installed but
  reached only through a relative or empty entry, or through a PATH that is not set. SPEC-cli 01's Output rule asks
  a refusal to say why and what to do, so this refusal names where Mortar looks for git and gives both fixes.
- **Nothing else moves.** `mr install` and `mr uninstall` are exempt from the floor, and their PATH reads are their
  own. A PATH that holds git on an absolute entry but no `mr` still gets exit 0, with no `mr` on PATH.

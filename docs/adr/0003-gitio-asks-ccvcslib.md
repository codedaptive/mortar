# 0003: gitio asks ccvcslib v0.3.0 for every git read and write

- Date: 2026-11-29
- Decided by: Bob's plan, step 2 (PLAN-finish-wuji-2026-11-27); the shape below by Designer-Mortar. The commit
  hooks are held for Bob (W4).
- Spec changed: SPEC-gitio, new section "Step 2: gitio asks ccvcslib" (the pin, the table from each gitio operation
  to its ccvcslib question, `Git` reduced to the repository folder, the op label, the version, the two runs outside
  gitio moved in, mr disk's quarantine dropped, the tests), and its header (gitio depends on ccvcslib). SPEC-gitio-3
  points at that table.

## Why
The plan moves every git read and write Wuji makes into ccvcslib, and gitio stops being a second git layer.
team-ccvcslib built Wuji's questions as its questions 31 to 74 and tagged v0.3.0. gitio keeps its operations and
their answers, so the crates above it change only where an answer differs. Its runner, argument builders and
parsers go, because ccvcslib now holds that knowledge in one place.

- `Git` loses `program` and `env`. ccvcslib runs the git it finds on `PATH` for every thread of the process, and
  keeps it while the file exists. It takes no environment from its caller except one operation label, so a shim
  cannot be given to one call. Removing the fields makes every test that used a git shim through them fail to
  compile, so none can pass without its shim. Such a test runs Wuji as a child process with the shim on `PATH`.
- mr disk's object quarantine goes. ccvcslib clears an inherited `GIT_OBJECT_DIRECTORY`, and asking for a
  quarantine option would mean another ccvcslib release for a check that writes only the blobs a save writes.
- The commit hooks stay as built in step 1 for now. ccvcslib's q74 is plain `git commit` in a working copy. Wuji's
  hooked commits are built from a tree with chosen parents, a squash outside any working copy, with refs moved
  through the op log after its intent is written and other staged entries kept. q74 cannot make those commits
  without redesigning save, commit-files and squash, so the choice goes to Bob.

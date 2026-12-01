# WO-land-6: the guard

Only Mortar moves integration and origin (feature list §4; mission Done 2). Two git hooks, both calling the
binary; the decision is a pure function in land.

## guard_install(git, refs) / guard_status(git)
- Writes `<common>/mortar/guard.json` {origin_branch, integration_branch, remote} and two hooks in the store's
  hooks dir (gitio hooks_path, honouring core.hooksPath): `reference-transaction` and `pre-push`, each one line
  running `mortar guard-hook <name>` after `#!/bin/sh`. On Windows the scripts are the same, and no exec bit is set
  or read: git for Windows runs a hook that begins `#!` with its own sh, which finds `mortar.exe` by the bare name
  (SPEC-platforms). A hook already there that is not Mortar's: refused, naming the file; Mortar
  never overwrites it. Repeat-safe. Worktrees share the store's hooks, so every folder is covered.
- A core.hooksPath that git resolves per worktree is refused before anything is written, guard.json included. The
  value is judged as written in the config, without expanding it. Unset, an absolute path, a value starting with
  `~` (git expands `~`, `~/` and `~user/` to a home folder) and a value starting with `%(prefix)/` (git expands it
  under its install prefix) each name one folder that every worktree shares, so they pass. Any other value, the
  empty one included, is refused naming the value: git resolves it against the top of each worktree, so hooks
  written for one folder would leave the others unguarded. A value git cannot read (a broken config, a non-UTF-8
  value) is a Git failure. A `~user/` value naming no user passes the check; git cannot expand it, so
  guard_install's first git read fails as a Git failure, before anything is written (git 2.56: every git command
  in that repository fails the same way).
- How (S-176 as amended): land exports a check with its own error type (`HooksPathError`, refusing as
  `Relative { value }`), not a GuardError variant, built on a pure decision over the value as written: the forms
  above pass, anything else is refused, and empty fails closed. guard_install's doc says its caller runs the check
  first. `mr guard install` runs it before
  guard_install and refuses with exit 3, giving why, and next: unset core.hooksPath or set it to an absolute path,
  then repeat `mr guard install --actor <name>`.

## guard_decide(hook, input lines, refs, op_moves) -> Allow | Refuse {why, owner, next}
- Pure. The caller (the cli's `mortar guard-hook`) reads guard.json into `refs`, MORTAR_OP and its open intent's
  moves (oplog open_intent) into `op_moves` (None when MORTAR_OP is unset or names no open intent; read only when
  guard_decide reads the input, so a committed or aborted run, whose exit git ignores, does not read it), and for
  pre-push the remote's push URLs (S-100). An input line that cannot be read is refused (fail closed); so is a
  missing guard.json while the hooks are installed.
- reference-transaction, state `prepared`: a line moving `refs/heads/<origin_branch>` or
  `refs/heads/<integration_branch>` is allowed only when MORTAR_OP names an open intent in the oplog that lists
  exactly this ref, old and new (S-60). Every other ref: allowed. States `committed` and `aborted`: allowed.
- A `ref:<target>` old or new value (a symbolic ref; S-152): on the origin or integration branch it is refused
  with only Mortar moves <ref>, whatever MORTAR_OP says (an intent lists object IDs); on every other ref it is
  allowed. `ref:` with an empty target cannot be read, so it is refused (fail closed).
- A line on the origin or integration branch whose old and new are the same object ID (not all-zero) moves
  nothing, so it is allowed, as a checkout of that branch writes (S-153).
- pre-push: a line whose remote ref is the origin or integration branch on `remote` is allowed only under the same
  MORTAR_OP rule (publish's op). The push is to `remote` when the hook's first argument is its name or its second
  (the URL) equals one of its push URLs (`git remote get-url --push --all`), exact text (S-100). Other remotes and
  refs: allowed.
- Refusal text: why (only Mortar moves <ref>), who owns it (the landing surface), what to do (`mr join`, or
  ask for a landing). Exit non-zero, so git aborts the transaction or the push.
- So a direct `git update-ref`, `git commit` on those branches, and `git push` to them are each refused, and
  Mortar's own move goes through.

## Tests
ZUT: guard_decide over every case as data; the hooks-path decision (unset, absolute, relative forms, empty). RIT (Nagatha; S-135): with the guard installed, update-ref, commit and push
against integration and origin are refused with nothing moved; land and publish pass; a foreign hook is not
overwritten; a relative core.hooksPath is refused with nothing written; with an absolute core.hooksPath installed
from one worktree, a direct update-ref on integration from another linked worktree is refused (S-176).

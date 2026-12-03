# WO-land-6: the guard

Only Wuji moves integration and origin (feature list §4; mission Done 2). Two git hooks, both calling the
binary; the decision is a pure function in land.

## guard_install(git, refs) / guard_status(git)
- Writes `<common>/wuji/guard.json` {origin_branch, integration_branch, remote} and two hooks in the store's
  hooks dir (gitio hooks_path, honouring core.hooksPath): `reference-transaction` and `pre-push`, each one line
  running `ccwuji guard-hook <name>` after `#!/bin/sh`. On Windows the scripts are the same, and no exec bit is set
  or read: git for Windows runs a hook that begins `#!` with its own sh, which finds `ccwuji.exe` by the bare name
  (SPEC-platforms). A hook already there that is not Wuji's: refused, naming the file; Wuji
  never overwrites it. Repeat-safe. Worktrees share the store's hooks, so every folder is covered.
- The script Wuji wrote before the rename (`exec mortar guard-hook <name>` after `#!/bin/sh`, exactly) counts as
  Wuji's own: guard_install replaces it. land also gives the rename's hook step (SPEC-oplog "The rename's move",
  step 2): each hook in the store's hooks dir whose text is exactly that old script is rewritten to the new one, and
  every other hook is left as it is. cli runs it after oplog's folder step and before its refs step.
- guard_status names whose each hook is; a hook guard_install wrote is labelled `wuji` (ADR 0028). An old script
  never reaches it, since the rename's hook step runs first.
- A core.hooksPath that git resolves per worktree is refused before anything is written, guard.json included. The
  value is judged as written in the config, without expanding it. Unset, an absolute path, a value starting with
  `~` (git expands `~`, `~/` and `~user/` to a home folder) and a value starting with `%(prefix)/` (git expands it
  under its install prefix) each name one folder that every worktree shares, so they pass. Any other value, the
  empty one included, is refused naming the value: git resolves it against the top of each worktree, so hooks
  written for one folder would leave the others unguarded. A value git cannot read (a broken config, a non-UTF-8
  value) is a Git failure. A `~user/` value naming no user passes the check; git cannot expand it, so
  guard_install's first git read fails as a Git failure, before anything is written (git 2.56: every git command
  in that repository fails the same way).
- On Windows (SPEC-platforms On Windows 11) a value starting with `/` or `\` also passes: git does not resolve it
  against the worktree top but reads it as one folder (the top of the current drive, or under Git for Windows'
  install), and guard_install writes where `hooks_path` says. A drive-relative value such as `C:x` is refused.
- How (S-176 as amended): land exports a check with its own error type (`HooksPathError`, refusing as
  `Relative { value }`), not a GuardError variant, built on a pure decision over the value as written: the forms
  above pass, anything else is refused, and empty fails closed. guard_install's doc says its caller runs the check
  first. `ccwuji guard install` runs it before
  guard_install and refuses with exit 3, giving why, and next: unset core.hooksPath or set it to an absolute path,
  then repeat `ccwuji guard install --actor <name>`.

## guard_decide(hook, input lines, refs, op_moves) -> Allow | Refuse {why, owner, next}
- Pure. The caller (the cli's `ccwuji guard-hook`) reads guard.json into `refs`, WUJI_OP and its open intent's
  moves (oplog open_intent) into `op_moves` (None when WUJI_OP is unset or names no open intent; read only when
  guard_decide reads the input, so a committed or aborted run, whose exit git ignores, does not read it), and for
  pre-push the remote's push URLs (S-100). An input line that cannot be read is refused (fail closed); so is a
  missing guard.json while the hooks are installed.
- reference-transaction, state `prepared`: a line moving `refs/heads/<origin_branch>` or
  `refs/heads/<integration_branch>` is allowed only when WUJI_OP names an open intent in the oplog that lists
  exactly this ref, old and new (S-60). Every other ref: allowed. States `committed` and `aborted`: allowed.
- A `ref:<target>` old or new value (a symbolic ref; S-152): on the origin or integration branch it is refused
  with only Wuji moves <ref>, whatever WUJI_OP says (an intent lists object IDs); on every other ref it is
  allowed. `ref:` with an empty target cannot be read, so it is refused (fail closed).
- A line on the origin or integration branch whose old and new are the same object ID (not all-zero) moves
  nothing, so it is allowed, as a checkout of that branch writes (S-153).
- pre-push: a line whose remote ref is the origin or integration branch on `remote` is allowed only under the same
  WUJI_OP rule (publish's op). The push is to `remote` when the hook's first argument is its name or its second
  (the URL) equals one of its push URLs (`git remote get-url --push --all`), exact text (S-100). Other remotes and
  refs: allowed.
- Evidence (10-evidence.md, ADR 0031): a line moving the origin branch, in either hook, to a commit that is not
  an ancestor of its old value is refused unless the rule's `publish` names are recorded for that commit, even
  under WUJI_OP; with no rule in the config it is refused too. A line on a ref under `refs/wuji/evidence/` is
  allowed only as a creation (old all-zero) under WUJI_OP; every other move of one is refused.
- How: `guard_decide_with_evidence(hook, input, refs, op_moves, rule: Option<&EvidenceRule>, evidence:
  &[OriginEvidence]) -> GuardVerdict` runs guard_decide first, and a refusal there stands; then it applies the
  evidence lines above. It stays pure: the caller reads the facts with `read_guard_evidence(git, hook, input,
  refs) -> Result<Vec<OriginEvidence>, GitError>`, one `OriginEvidence {old, new, backward, names}` per origin line,
  `backward` being whether `new` is an ancestor of `old` (a failed ancestor read counts as not backward, so the
  rule applies) and `names` the names of `new`'s readable records. An origin line with no fact of its own is
  refused (fail closed). The cli's guard-hook calls only these two.
- Refusal text: why (only Wuji moves <ref>), who owns it (the landing surface), what to do (`ccwuji join`, or
  ask for a landing). Exit non-zero, so git aborts the transaction or the push.
- So a direct `git update-ref`, `git commit` on those branches, and `git push` to them are each refused, and
  Wuji's own move goes through.

## Tests
ZUT: guard_decide over every case as data; the hooks-path decision (unset, absolute, relative forms, empty). RIT (Nagatha; S-135): with the guard installed, update-ref, commit and push
against integration and origin are refused with nothing moved; land and publish pass; a foreign hook is not
overwritten; a relative core.hooksPath is refused with nothing written; with an absolute core.hooksPath installed
from one worktree, a direct update-ref on integration from another linked worktree is refused (S-176).

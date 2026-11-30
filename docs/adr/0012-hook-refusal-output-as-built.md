# 0012: a commit hook's refusal in the cli's output, as built

- Date: 2026-11-30
- Decided by: Designer-Mortar, on cli's round-2 squash for Wuji step 2 (cli #6432, #6444; Orc #6445).
- Spec changed: SPEC-cli 01 "Output" (a commit hook's refusal: exit 3, the text lines, the `--json` fields `hook`,
  `code` and `output`, owner and next); SPEC-cli 02 (save) and 06 (squash, commit-files) point to it.

## Why
- **The fields follow the type.** SPEC-cli said a refusing hook's output is shown but named no `--json` fields.
  gitio's `HookedCommitRefusal` (ccvcslib's answer, ADR 0010) gives the hook's name, its code and its stdout then its
  stderr as one text. The two streams are no longer kept apart, so the output has one field: `output`, beside `hook`
  and `code`.
- **The code is always a number.** gitio gives the hook's exit code, or 128 plus the signal for a hook a signal
  killed, so `code` is never null.
- **One place for every verb.** save, the save `mr join` makes, squash and commit-files all refuse the same way. The
  rule is written once, in 01 "Output", and the verb sections point to it.
- **What is not yet so.** Until the removal round, `mr commit-files` in the integration folder still reports through
  gitio's old `HookRefusal`, with `stdout` and `stderr` apart; it moves onto these fields when land's
  `commit_files_with_hooks` gives a `HookedCommitRefusal` (SPEC-land 03).

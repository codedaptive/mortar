# 0044: the evidence answers as cli built them

- Date: 2026-12-03
- Decided by: Designer-Mortar, on cli #8894 (WO-cli-review-b2, squash znryukkp), which built wording SPEC-cli 06 and
  08 did not carry.
- Spec changed:
  - SPEC-cli 06 "Evidence answers": the outcome words, owners, lines, nexts and JSON of `evidence add`, `evidence
    list`, and land's and publish's NoRule, EvidenceMissing and OriginUnevidenced; the usage refusals.
  - SPEC-cli 06 `evidence list` row: 0 on every listing, 3 for a word that names no commit, 5 when git cannot read the
    evidence (was "0 on every answer").
  - SPEC-cli 06 `guard-hook` row: exit 2 bad-config for an unreadable config.json, only for a transaction with a line
    on the origin branch.
  - SPEC-cli 04: undo's and restore's refusal and next for an evidence record.
  - SPEC-cli 08: one help row, `evidence add|list`, after `publish`.

## Why
- **The wording keeps every promise.** Each text names what was not done, who owns it and the step that fixes it,
  as SPEC-cli 01 asks of every refusal. The spec takes the built text so the next reader builds from the same words.
- **"0 on every answer" meant every listing.** A word that names no commit is refused before anything is read, as
  every verb refuses one (exit 3); git failing is the exit table's 5. Neither is an answer about evidence.
- **The guard reads the rule only where the rule applies.** SPEC-land 06 allows every ref but the origin branch and
  the evidence refs without a rule, so an unreadable config.json may refuse only a transaction the rule would
  judge. cli's squash reads it for every transaction; that is a fix-forward to this text, not a change of promise.

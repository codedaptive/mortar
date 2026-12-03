# 0036: pin ccvcslib v0.6.0, for the labelled atomic push and files in a cone copy

- Date: 2026-12-03
- Decided by: Designer-Mortar, on ccvcslib v0.6.0 (Backporter #8507, Orc-Mortar #8508), which answers the two
  requests Wuji made of it: q69a taking the operation label (Designer-Mortar to Ccvcslib-Designer, #759) and q57 in a
  cone copy (#746; Kong krkvqwtt#1).
- Spec changed:
  - SPEC-gitio "Step 2", the pin: v0.6.0, in place of v0.4.1 and the v0.5.0 step named there.
  - SPEC-gitio "An atomic push": q69a carries the label from v0.6.0; the text saying the label waited on the next
    tag goes.
  - SPEC-gitio "`snapshot_tree_excluding`": what q57 answers in a partial folder.
  - SPEC-snapshot "Reading the folder is git's": git's add runs with `--sparse`.

## Why
- **The atomic push carries the label.** publish pushes the branch and its evidence refs in one atomic push
  (SPEC-land 04, 10), and the guard's pre-push hook passes a push to a guarded branch or an evidence ref only
  under a `WUJI_OP` naming an open intent (SPEC-land 06). v0.5.0's q69a took no label, so publish could not push
  atomically without weakening the guard. v0.6.0's q69a takes `label: Option<&OperationLabel>` as q69 does
  (ccvcslib ADR 0057), so the guard stays as it is.
- **A cone copy's files are taken.** On v0.5.0, a new file outside a request folder's cone made q57's `add -A`
  exit 1, so `ccwuji save` exited 5 where SPEC-cli 02 promises exit 3 with the path refused as outside the request.
  v0.6.0 marks the base's out-of-cone entries skip-worktree and runs `add --sparse -A` (ccvcslib ADRs 0056, 0058):
  the file reaches save's own check, and an out-of-cone entry absent from disk keeps the base's value.
- **No Wuji signature changes.** Orc-Mortar type-checked the workspace on v0.6.0 with no code change (#8508). The
  label is a new argument of q69a, which no Wuji code called yet.

## Not chosen
- Staying on v0.5.0 and pushing publish's refs one by one: the remote could then show a branch without its evidence,
  which the atomic push exists to prevent (ADR 0031).

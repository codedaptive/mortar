# 0043: undo and restore never create an evidence record

- Date: 2026-12-03
- Decided by: Designer-Mortar, on Coord-oplog #8890 (oplog's approved squash qkwrtnqz, refuse_evidence_moves, also
  refuses a create; Kong #8889).
- Spec changed: SPEC-oplog WO-oplog-2: undo and restore refuse to create, move or delete a ref under
  `refs/wuji/evidence/`; a record is created only by an `evidence-record` or `evidence-fetched` op; the ZIT adds the
  create case.

## Why
- **A record is written by the one op that checks it.** SPEC-land 10 creates a record only through record_evidence
  (`evidence-record`) or publish's catch-up (`evidence-fetched`), each with its own key and an expected-absent
  write. A record brought back by undo or restore would be one no such op wrote, so the code's refusal keeps the
  promise ADR 0038 made: records are written once, by Wuji's record ops, and never moved.
- **Nothing is lost by refusing.** A record that should exist is recorded again with `ccwuji evidence add`, which
  answers AlreadyRecorded when it stands.

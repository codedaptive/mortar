# 0039: evidence as built (WO-land-10)

- Date: 2026-12-03
- Decided by: Designer-Mortar, on Orc-Mortar #8721 (Coord-land's WO-land-10 hand-back, "Doc wording").
- Spec changed:
  - SPEC-land 10: `record_evidence`'s file, answer and error types and its op (`evidence-record`); `evidence_for`'s
    `EvidenceEntry`; `missing_evidence`'s types; the checked entries (`EvidenceChecked`, `CheckedPublish`, None as
    NoRule) and that cli calls only them; publish's check order; the catch-up's `refs/wuji/fetched/` refs and its
    `evidence-fetched` op.
  - SPEC-land 04 step 1: the atomic push's order and leases, and the intent listing each evidence ref as a creation.
  - SPEC-land 06: `guard_decide_with_evidence` and `read_guard_evidence`, with `OriginEvidence`.

## Why
- **The build kept the spec's promises and named what the spec left open.** Each item is a name, a type or an
  order the spec did not give: one record per op, refused before git runs for a bad name or detail, a missing rule
  answered before anything is read, the guard kept pure by reading its facts first, and fail-closed where a fact
  cannot be read. None changes what Wuji promises, so the spec takes the built form rather than sending land back.
- **Evidence refs are leased absent.** A record is written once (SPEC-land 10), so the push may only create one. A
  remote already holding the same record answers it as up to date (ccvcslib q69a); a different one refuses the
  whole push, which is the binding working.
- **Fetched records go through the op log.** The guard lets only Wuji's own op create a record, so the catch-up
  fetches the remote's records beside them and creates each local one with an op, as `ccwuji evidence add` does.

# 0038: publish names an unevidenced origin; undo and restore never move an evidence record

- Date: 2026-12-03
- Decided by: Designer-Mortar, on Orc-Mortar #8688 (Coord-land #8686, WO-land-10).
- Spec changed:
  - SPEC-land 10 "Where it is checked" and SPEC-land 04 step 1: a remote commit without the `publish` evidence is
    `OriginUnevidenced {found, names}`, not OriginMoved; the local origin stays and nothing is backed out.
  - SPEC-oplog WO-oplog-2 and its tests: undo and restore refuse to move a ref under `refs/wuji/evidence/`.

## Why
- **OriginUnevidenced is a different outcome, so it is a different answer.** OriginMoved fast-forwards the local
  origin, backs the landing out and says land again. A remote commit without its evidence does none of that: it is
  not taken in, the landing stays in flight, and the next step is to record the evidence or ask whoever pushed it.
  SPEC-land 10 already said all of this, but under OriginMoved's name, so a caller would have had to read the text to
  tell the two apart. The lead built it as its own variant, and the spec now names it. Once the evidence is
  recorded, publish again meets the moved remote with its evidence and answers OriginMoved as usual.
- **A record is never moved, by anyone.** SPEC-land 10 says a record is written once and never moved, and the guard
  refuses every move of one but its creation. oplog's undo could still pick the op that created a record and delete
  it. The refusal is placed on the ref rather than on the op's kind, so restore is covered too, and so is any later
  op that touches a record. `ccwuji undo`'s own scope (an op on the request's own refs) never reaches a record; the
  rule is for every other caller of oplog.

## Not chosen
- Keeping OriginMoved with a flag for the missing evidence: one name for two outcomes that move different refs.
- Refusing undo by the op's kind (`evidence-record`, `evidence-fetched`), as Orc proposed: it leaves restore open and
  needs a new kind added to the list each time.

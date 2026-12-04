# 0041: the evidence verbs' exits and lines

- Date: 2026-12-03
- Decided by: Designer-Mortar, on cli's #8818 (WO-cli-review-b2), which named four points SPEC-cli 06 left open.
- Spec changed:
  - SPEC-cli 06 `evidence add`: BadDetail exit 3, as BadName; Git and Oplog exit 5; an unreadable `--file` exit
    2; the record's file is named by the path's last component.
  - SPEC-cli 06 `evidence list`: exit 0 on every answer; with no `evidence` key the records are followed by NoRule's
    line and next; with both lists empty, by "no evidence required by this repository's rule".
  - SPEC-cli 06 `publish`: OriginUnevidenced (ADR 0038) is exit 3 with its next; land and publish name NoRule and
    EvidenceMissing; the land, publish and guard-hook rows name the checked entries cli calls (ADR 0039).
  - SPEC-cli 06 `guard status`: the "no evidence required" line SPEC-land 10 already gives it.

## Why
- **Each answer follows a table that already exists.** A detail with a line break is refused input, like a bad
  name (exit 3); git or the op log failing is the exit table's 5 (SPEC-cli 01 "Exit codes"); a `--file` that
  cannot be read is a bad argument, as a blank `--message` is (exit 2).
- **A read-only verb reports, it does not refuse.** `evidence list` changes nothing, so a missing rule is a line
  in its answer, not an exit 3. It keeps "no rule set" and "nothing required" apart, as SPEC-land 10 does: a
  missing key never means "none".
- **The publish and guard status lines were owed.** ADR 0038 added OriginUnevidenced and SPEC-land 10 gave guard
  status its line; SPEC-cli 06 had not caught up.

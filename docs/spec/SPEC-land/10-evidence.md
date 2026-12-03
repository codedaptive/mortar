# WO-land-10: evidence, bound to the exact commit (ADR 0031)

Governed by: Bob, 2026-12-02 (creator #7777, required): "Keeps the main branch clean" must be true in Wuji itself.
Land and publish take a configured evidence rule and refuse without it, bound to the exact integration commit
being published; the guard enforces the same. Wuji still runs no tests and reviews no code: the caller proves and
reviews, then records that it did, and Wuji refuses to move the protected branches without that record.

## An evidence record
- One record says that one named piece of evidence holds for one commit: `name` (lowercase letters, digits and
  `-`, 1 to 40 characters, e.g. `approval`, `ccjin-proven`), `commit` (full object ID), `tree` (that commit's tree),
  `actor`, `time` (UTC, RFC 3339), `detail` (one line of text, may be empty) and `file` (the attached file's name
  and size, or null).
- Stored in git, so plain git can read it: ref `refs/wuji/evidence/<commit>/<name>` points to a commit object with
  no parent whose tree holds `evidence.json` (the record, written as oplog's JSON writer writes) and, when a file
  was attached, that file as `attachment`. Its message is `evidence <name> for <commit>`.
- A record is written once and never moved. Writing the same name for the same commit again: the same `detail`
  and the same attachment bytes is already done (exit 0); anything else is refused (exit 3), naming the record
  that stands. There is no replace and no delete verb; sweep leaves these refs alone.
- `record_evidence(git, name, commit, actor, detail, file) -> Recorded | AlreadyRecorded | Differs`: writes the
  objects (gitio `write_blob` for `evidence.json` and the attachment, `tree_of_files`, then `commit_tree` with no
  parent), then creates the ref through one oplog apply with expected old value "absent", so two writers racing
  for one name and commit cannot both win.
- `evidence_for(git, commit) -> Vec<Record>`: reads every record under `refs/wuji/evidence/<commit>/`. A record
  whose `commit` or `tree` does not match its ref's commit and that commit's tree is not evidence: it is listed as
  unreadable and counts as missing. Each record's objects are read with their own gitio `object_bytes` call, so a
  record whose objects are gone, or whose `evidence.json` cannot be parsed, is that record unreadable (counted as
  missing), never a failure of the whole answer.

## The rule
- Repository config (SPEC-cli 01 "Config") key `evidence`: `{"land": [<name>...], "publish": [<name>...]}`.
  - `land`: each name must be recorded for every squash commit land_batch takes, before it touches integration.
  - `publish`: each name must be recorded for the exact integration commit publish would push (the batch tip),
    and each `land` name must still be recorded for every member squash of that batch.
  - Example, Bob's: `{"land": ["approval"], "publish": ["ccjin-proven"]}`: a reviewer approves each squash, and
    ccjin's proof is recorded for the integration commit the tests ran on.
- `missing_evidence(git, rule, stage, commits) -> Vec<{commit, name}>`: pure over `evidence_for`'s answers.
- With no `evidence` key in the config, land and publish refuse (exit 3): no evidence rule is set; next: set one
  with `ccwuji init --require-land <name> --require-publish <name> --replace`, or `--require-none`. Both lists
  empty is the operator's explicit choice to require nothing; land, publish and `ccwuji guard status` then say
  "no evidence required by this repository's rule" on every answer. A missing key never means "none".

## Where it is checked
- land_batch (03): after Repeat and Resume are decided and before any write, a squash missing a `land` name is
  refused: `EvidenceMissing {commit, names}`, nothing written. Repeat and Resume are not re-checked: they finish a
  landing already allowed.
- publish (04): before step 1, the batch tip missing a `publish` name, or a member squash missing a `land` name, is
  refused: `EvidenceMissing`, nothing pushed, nothing moved. A repeat that finds its push intent open and the push
  landed finishes step 2 without re-checking: the evidence was checked before that push.
- The push (04 step 1) carries the evidence refs of the batch tip and of each member squash with the branch, in one
  atomic push, so the remote holds the same binding.
- The guard (06) refuses a move of the origin branch, local or pushed to `remote`, to a commit that is not an
  ancestor of its old value unless the `publish` rule holds for that commit; and it refuses any move of a ref under
  `refs/wuji/evidence/` except its creation by Wuji's own op (WUJI_OP, as for the branches).
- publish's catch-up after OriginMoved (04 step 1) fetches the evidence refs of the remote's commit with the
  branch. A remote commit without the `publish` evidence is not taken in: the local origin branch stays, the answer
  is OriginMoved naming the commit as published without evidence, and next: record it (`ccwuji evidence add <name>
  <commit>`) once it is proven, or ask whoever pushed it.
- Nothing else is gated: squash, would-merge, rereview and after-publish read and write as before.

## Tests
- ZUT: `missing_evidence` over records and rules (names missing, a record whose tree does not match, both stages);
  the record's JSON; the name rule.
- ZIT (land zone): record, repeat, a differing repeat refused; land refused without `approval` and allowed with it;
  publish refused without `ccjin-proven` on the batch tip, and refused when a member's approval is missing; the
  push carries the evidence refs to a throwaway bare remote.
- RIT (Nagatha): through the binary, a guarded repository: `git update-ref` of the origin branch to an evidenced
  commit is still refused (only Wuji moves it); `git update-ref refs/wuji/evidence/...` is refused; publish without
  the rule's evidence exits 3 with nothing pushed.

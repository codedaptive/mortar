# 0031: The outside review's promises, kept in Wuji itself

- Date: 2026-12-02
- Decided by: Bob, through creator #7777 (required, alongside the Windows step): a blind outside review of Wuji,
  and his rule for it, "bring the code up to the promises; never weaken the promise to fit the code". Five points:
  evidence bound to the published commit, enforced by land, publish and the guard; one operator flow; every `need`
  widening recorded and counted; save listing what it saved and refusing what it should not save unless named; the
  tokens-saved line giving the number only. Designer-Mortar decided how, as listed under Why, with no question to
  Bob, as creator asked. Written for Bob's review on his return.
- Spec changed:
  - SPEC-land 10, new: the evidence record, the rule, and where it is checked. SPEC-land 00 (the caller's
    approval is now recorded and checked), 03 (land refuses), 04 (publish refuses; its push carries the evidence),
    06 (the guard enforces the rule and protects the evidence refs).
  - SPEC-cli 01: the config keys `evidence` and `save_refuse` and their init flags; the tokens-saved line.
  - SPEC-cli 02: save's two checks, `--path`, the list of what was saved; join saves by the same rule.
  - SPEC-cli 05: `ccwuji stats`. SPEC-cli 06: `ccwuji evidence add` and `ccwuji evidence list`.
  - SPEC-cli 08: `ccwuji help operator`, and the help tables' new rows.
  - SPEC-folders WO-folders-2: each widening `need` appends to `needs.jsonl`.
  - SPEC-snapshot WO-snapshot-3: the save check and the saved-path list.
  - SPEC-gitio (added the same day, Orc #7827 from Coord-gitio #7820): `push_labelled`'s `atomic`, which
    publish's push of the branch with its evidence needs. A remote without atomic pushes fails rather than taking
    the branch without its evidence.
  - SPEC-platforms (cli #7774, carried in the same change): the Windows gates install's tests may keep, and the
    `--json` item for a moved binary.

## Why
- **Evidence is a record in git, not a test run.** Wuji runs no tests and reviews no code. That stays true. What
  changes is that it no longer takes the caller's word: a protected move needs a record, written by whoever proved
  or approved, naming the exact commit and its tree. A ref under `refs/wuji/evidence/<commit>/` is readable with
  plain git, travels with a push, and can be written once only, through an oplog apply with an expected old value of
  "absent".
- **Two stages, because a landing is a batch.** An approval is given to a squash; tests run on the integration
  commit the batch makes, which is a merge whenever integration was not the squash's parent. So `land` names are
  checked on each squash before it lands, and `publish` names on the exact integration commit being published, with
  each member's `land` names checked again. Bob's example, `require = ["ccjin-proven", "approval"]`, maps to
  `{"land": ["approval"], "publish": ["ccjin-proven"]}`.
- **No rule set is a refusal, not "none".** A default of "no evidence" would leave the promise to the harness again.
  `--require-none` exists for a repository that wants Wuji's other help without the gate, and every land, publish and
  guard status answer then says so. Repositories configured before this change must add a rule; codeteam-jj's switch
  order at step 5 has to set one.
- **The guard checks the same rule.** The hooks already refuse a move of the protected branches that Wuji did not
  make. They now also refuse a forward move of the origin branch, by anyone, to a commit without the `publish`
  evidence, and any write to an evidence ref but its creation by Wuji. A move back to an ancestor (a restore) needs no
  evidence: it publishes nothing new.
- **The push carries the evidence.** One atomic push of the branch and its evidence refs, so the remote shows the
  same binding the local repository checked.
- **Opaque names.** Wuji does not read a ccjin receipt or a review. `--file` attaches one, kept in the record's tree,
  so the proof travels with the claim. Reading a receipt would tie Wuji to one tool; the binding to the exact commit
  is what the reviewer asked for.
- **Operator flow as help text.** The repository holds no other markdown (product rules), and help ships in the
  binary, so the flow matches the installed version, as the agent's skill does. Seven steps, one command each.
- **`needs.jsonl`, not the op log.** `need` moves no ref, and a ref-less op would mean nothing to recover. The folder
  record dies with the folder; the count must not. One line per widening; a repeat writes one only where a
  kill lost the line (later, 2026-12-02: the record is written first, so the repeat mends the gap).
- **Save's checks.** The request's paths are the work order's plus what `need` added, so `need` is the way to widen
  them on purpose. A root file is outside them: it is in the folder for the build. Secrets and build-output patterns
  are checked on added and modified paths only: deleting a leaked key must never be refused. `--path` names a file
  to save as it is; it is not a second `need`. Join saves first, so it takes the same checks.
- **The tokens line gives the number only.** The line used to end by telling the agent what to say in its reply
  (`crates/cli/src/savings/savings_line.rs`). An answer from a tool must not steer what an agent tells its user.
  The breakdown stays in `--json` and in a verb's help; the off switch stays.

## Not chosen
- **One flat list checked only at publish:** an approval of a squash could not be checked before it touched
  integration, and would have to be re-given on a merge commit nobody reviewed.
- **Git notes for evidence:** one notes ref holds every note, so two writers race on it, and a note can be rewritten
  in place.
- **Reading ccjin's receipts in Wuji:** a dependency on one tool's format, and Wuji would then be judging tests.
- **Refusing everything outside the request's paths, with no way to name it:** a request sometimes must touch a
  root file; naming it keeps that deliberate and visible.

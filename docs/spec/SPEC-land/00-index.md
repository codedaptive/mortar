# SPEC land: index (Designer-Mortar, 2026-11-14)

Governed by: mission (What it must match 2; Done 1, 2, 3), feature list §2 (squash, would-it-merge, re-review, land,
after a publish), §4 (the guard), §5 (bisect, backup), SPEC-branch-flow-v5.5 §7-§10 (stages 4-7), 6-TO-FORGE §2.
Crate `land` depends on join and snapshot (Layout), and on gitio and oplog below them. One file per order here.

Rules for every order (settled calls S-56..S-61 in team/settled.md):
- `LandRefs {origin_branch, integration_branch, remote}` comes from the caller on every call (S-56). Wuji holds
  no default names. The protected list is the origin branch (S-29); integration is guarded but may go back to origin.
- The caller (cli) holds lock `land` and has run oplog recover (S-16), reads folder records, and moves folders
  (S-23, S-47). land moves refs only, every move through oplog apply or apply_protected, with its expected old value.
- Who may land and in what order are the caller's (feature list §7). Whether a squash is approved and the
  integration commit proven is the caller's to decide and to record; land and publish refuse a commit that lacks
  the evidence the repository's rule names (10-evidence.md, ADR 0031). land checks only what git can show: the
  evidence records are git refs.
- Tests (S-158): ZUT for decisions and parsers on data; RIT (Nagatha; S-135) on throwaway repositories, with a throwaway
  bare repository as the remote.

| Order | File | Needs first |
|---|---|---|
| WO-land-1 squash, would-it-merge | 01-squash.md | nothing new: can start now |
| WO-land-2 re-review diff | 02-rereview.md | nothing new |
| WO-land-3 land, back out | 03-land.md | WO-land-1 |
| WO-land-4 publish | 04-publish.md | WO-land-3, WO-gitio-13 (push, fetch) |
| WO-land-5 after a publish | 05-after-publish.md | WO-land-4 |
| WO-land-6 the guard | 06-guard.md | WO-oplog-9 (WUJI_OP), WO-gitio-13 (hooks path) |
| WO-land-7 bisect | 07-bisect.md | WO-gitio-13 (first_parent_list); a gitio fill of the probe worktree; snapshot's exported runner (WO-snapshot-5, S-76) (S-78) |
| WO-land-8 backup to the remote | 08-backup.md | WO-gitio-13 |
| WO-gitio-13, WO-oplog-9 | 09-below.md | - |
| WO-land-10 evidence: the record, the rule, the checks in land, publish and the guard (ADR 0031) | 10-evidence.md | WO-land-3, WO-land-4, WO-land-6 |

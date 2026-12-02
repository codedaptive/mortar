# ACCEPT-1: the flow (mission Done 1)

"Two zones. Requests are made, saved and joined; a zone moves under a request and the join rebases it; a conflict
is listed, handed over, resolved and joined; a squash is made, checked for merging, re-reviewed after an edit, and
landed; a failed integration test puts integration back on origin; a publish is refused when origin moved; after a
publish the other zone is replayed onto the new origin."

## Set-up
- Repo with `src/a/`, `src/b/`, a root file, one commit; bare remote `origin` holding it as `main`; `integration`
  at the same commit. `ccwuji init --actor accept --origin main --integration integration --remote origin
  --zone a=src/a --zone b=src/b --root-file Cargo.toml` (any root file). `ccwuji guard install` (step 2 tests it).
- `ccwuji folder zone a <dir>`, `ccwuji folder zone b <dir>`.

## Checks, in order (each one line in the report)
1. Requests made: `ccwuji folder request a r1 <dir> --paths src/a`, same for `a r2` and `b r3`. Each folder holds
   only its paths plus root files (sparse).
2. Saved: edit in r1, `ccwuji save "r1: first"`; the request branch has one commit with the three Wuji trailers.
3. Joined: `ccwuji join` in r1: Joined (zone a moved forward to r1's tip); `next: wait for the zone's tests`.
4. A zone moves under a request: r2 edits another file of src/a and saves; zone a has r1 now; `ccwuji join` in r2:
   Rebased, the folder moved to the new tip, the line saying its unit tests must run again.
5. A conflict: r2 edits a line r1 also edited (a new r1 edit joined first); `ccwuji join` in r2: exit 1, the file
   listed, `next: ccwuji resolve`; the folder holds no markers and is not half-merged.
6. Handed over and resolved: `ccwuji resolve` writes markers (exit 1); the drive fixes the file; `ccwuji resolve`
   then `ccwuji join`: joined; zone a holds both changes.
7. Squash made: `ccwuji squash a`: exit 0 with a change ID and a commit; one commit on origin's tip whose message
   names r1 and r2.
8. Checked for merging: `ccwuji would-merge <change ID>`: exit 0 (yes). A second check against a commit made to
   conflict with integration: exit 1, files listed.
9. Re-reviewed after an edit: r1 (re-made or a new request r4 in zone a) edits and joins; `ccwuji squash a` again
   gives the same change ID and a new commit; `ccwuji rereview <first squash> <second squash>`: the diff holds only
   that edit.
10. Landed: `ccwuji land <second squash commit>`: exit 0; integration holds it.
11. A failed integration test: the drive declares the test failed and runs `ccwuji back-out`: integration is back
    at origin's commit; nothing on origin changed; the squash still exists.
12. Publish refused when origin moved: land again; then the second clone commits and pushes to origin `main`
    directly; `ccwuji publish`: exit 3, OriginMoved, says land again; origin holds the other clone's commit only;
    integration is back on the fetched origin; nothing lost (the squash commit still reachable from its ref).
13. Published: `ccwuji land` the squash again (onto the new origin), `ccwuji publish`: exit 0; the remote's `main`
    and the local origin branch both at the landed commit.
14. The other zone replayed: zone b has a joined request (r3, done before step 7); `ccwuji after-publish a --move b`:
    zone b's branch now sits on the new origin with r3's change; zone a on origin; `git log` shows ordinary commits.
15. Plain git throughout: after the step, `git fsck` is clean and `git worktree list` shows every folder as an
    ordinary worktree.

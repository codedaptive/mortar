# ACCEPT-2: the guard (mission Done 2)

"A direct `git update-ref`, `git push` and `git commit` against integration and origin are each refused, and
Wuji's own move goes through."

## Set-up
ACCEPT-1's set-up through `ccwuji guard install`, a squash ready to land.

## Checks (each one line; each refusal also checks the ref did not move and the message names why, owner, next)
1. `git update-ref refs/heads/integration <other commit>`: refused, integration unmoved.
2. `git update-ref refs/heads/main <other commit>`: refused, main unmoved.
3. `git commit` on a checkout of integration (a plain worktree the drive makes on it): refused, branch unmoved.
4. Same for `main`.
5. `git push origin <commit>:refs/heads/main` from the working repo: refused; the remote unmoved.
6. The same push by the remote's URL instead of its name: refused (S-100).
7. `git push origin <commit>:refs/heads/integration` if integration is pushed in this set-up; otherwise noted as
   not applicable in the report.
8. Wuji's own moves go through: `ccwuji land <squash>` moves integration; `ccwuji publish` moves origin and the
   remote; each exit 0.
9. Unguarded refs move freely: `git update-ref refs/heads/scratch <commit>` succeeds.

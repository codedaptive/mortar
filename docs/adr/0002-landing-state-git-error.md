# 0002: read_landing_batch reports a failed common-dir lookup as a git error

- Date: 2026-11-28
- Decided by: Designer-Mortar, on Orc-Mortar's request (#5747); the variant came with land's squash lrrrpwzx
- Spec changed: SPEC-land 03, `read_landing_batch`: it answers LandingStateError::Git (the repository's path and
  the git error) when the common dir cannot be found; reading the state answers Read or Corrupt.

## Why
LandingStateError had no variant for git, so a failed git lookup of the common dir was answered as Read, a file
read error, on the repository's path. That named the wrong cause. The new Git variant reports what failed.

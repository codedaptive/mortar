//! check_hooks_path: read core.hooksPath as written, through gitio, and refuse a value git would resolve per worktree.
//! It only calls gitio, so it has no sibling unit test; its decision is decide_hooks_path, with decide_hooks_path_tests.
//! tests/land_rit/check_hooks_path.rs runs it on throwaway repositories: unset, absolute and `~/` values pass,
//! relative and empty values are refused, a broken config is a Git failure, and none of them writes anything.

use gitio::Git;

use super::decide_hooks_path::decide_hooks_path;
use super::HooksPathError;

/// Refuses a core.hooksPath that git would resolve per worktree. Callers must run it before guard_install, which would
/// otherwise put hooks only where git looks from its own worktree. A value gitio cannot read (a broken config, or a
/// value that is not UTF-8) is a Git failure.
pub fn check_hooks_path(git: &Git) -> Result<(), HooksPathError> {
    decide_hooks_path(git.hooks_path_configured().map_err(HooksPathError::Git)?.as_deref())
}

//! Git::disk_usage_only: the disk bytes a set of refs alone holds. It asks ccvcslib's question 50
//! (`bytes_only_reached_by`) in the repository and returns its answer unchanged; git_disk_usage_only_tests.rs covers
//! the empty list.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The on-disk bytes, as `git rev-list --disk-usage` counts them (packed size for a packed object, file size for a
    /// loose one), of the objects git's walk finds reachable from `refs` and not from any other ref, HEAD and each
    /// linked worktree's HEAD included: a ref checked out somewhere, or contained in a detached HEAD, counts 0. An
    /// empty `refs` answers 0 without running git.
    ///
    /// An upper bound, accepted: an exact walk over every other ref's objects costs far more, for a figure that only
    /// guides a sweep. The walk stops at other refs' tips and the parents they share, so an object the given refs share
    /// with another ref that none of those holds directly (a blob re-added from an older commit, or the whole tree of a
    /// parentless commit) is still counted.
    ///
    /// Errors: a ref not starting with `refs/`, or holding `..`, `@{`, a NUL, whitespace or any of `^ ~ : ? * [ \`, is
    /// an error with no code before git runs; an unknown ref is git's error (code 128, stderr naming it).
    pub fn disk_usage_only<S: AsRef<str>>(&self, refs: &[S]) -> Result<u64, GitError> {
        Ok(GitVcs::default().bytes_only_reached_by(
            &self.repo,
            &refs.iter().map(|name| name.as_ref().to_owned()).collect::<Vec<String>>(),
        )?)
    }
}

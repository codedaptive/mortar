//! CommitPathsFailure: why commit_paths wrote no commit, or wrote one and could not set the folder's index. A
//! declaration, its From and its std::error::Error impl: its Display is commit_paths_failure_display, tested per
//! variant in commit_paths_failure_display_tests.rs. The integration tests in tests/snapshot/forms_commit_paths.rs
//! get HookRefused and Paths (listed in commit_paths.rs).

use crate::CommitPathsError;

/// Derives Debug only, as CommitPathsError does.
#[derive(Debug)]
pub enum CommitPathsFailure {
    /// Any CommitPathsError from commit_paths_through's path checks, tree build, commit or index step, unchanged.
    Paths(CommitPathsError),
    /// A pre-commit or commit-msg hook refused the commit: no commit was written and the index was not touched. The
    /// refusal carries the hook's name, exit code (128 plus the signal for a hook killed by one) and its stdout then
    /// stderr as one text.
    HookRefused(gitio::HookedCommitRefusal),
}

impl From<CommitPathsError> for CommitPathsFailure {
    fn from(error: CommitPathsError) -> Self {
        CommitPathsFailure::Paths(error)
    }
}

impl std::error::Error for CommitPathsFailure {}

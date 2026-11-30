//! HookedCommitFilesCommitError from snapshot's CommitPathsFailure, so commit_files_with_commit_hooks carries
//! commit_paths' refusals out. hooked_commit_files_commit_error_from_failure_tests covers it.

use crate::landing::{CommitFilesError, HookedCommitFilesCommitError};
use snapshot::CommitPathsFailure;

impl From<CommitPathsFailure> for HookedCommitFilesCommitError {
    /// Paths(e) as CommitFiles(CommitFilesError::Paths(e)); HookRefused(r) as Refused(r).
    fn from(error: CommitPathsFailure) -> Self {
        match error {
            CommitPathsFailure::Paths(error) => HookedCommitFilesCommitError::CommitFiles(CommitFilesError::Paths(error)),
            CommitPathsFailure::HookRefused(refusal) => HookedCommitFilesCommitError::Refused(refusal),
        }
    }
}

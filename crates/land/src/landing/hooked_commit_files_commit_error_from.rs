//! HookedCommitFilesCommitError from a CommitFilesError, so commit_files_steps carries its refusals into
//! commit_files_with_commit_hooks. hooked_commit_files_commit_error_from_tests covers it.

use crate::landing::{CommitFilesError, HookedCommitFilesCommitError};

impl From<CommitFilesError> for HookedCommitFilesCommitError {
    /// The refusal unchanged, as CommitFiles.
    fn from(error: CommitFilesError) -> Self {
        HookedCommitFilesCommitError::CommitFiles(error)
    }
}

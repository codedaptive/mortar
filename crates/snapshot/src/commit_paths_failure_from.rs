//! CommitPathsFailure from a CommitPathsError, which becomes Paths unchanged, so `?` carries commit_paths_through's
//! errors. commit_paths_failure_from_tests covers it.

use crate::{CommitPathsError, CommitPathsFailure};

impl From<CommitPathsError> for CommitPathsFailure {
    /// The error unchanged, as Paths.
    fn from(error: CommitPathsError) -> Self {
        CommitPathsFailure::Paths(error)
    }
}

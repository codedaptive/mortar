//! GitError from TreeWithPathsAnswerError: lets a caller that wants only a GitError use `?` on
//! Git::tree_with_paths_answered.

use crate::{GitError, TreeWithPathsAnswerError};

/// A refusal becomes a GitError with no exit code, no args and the refusal's Display text as stderr; an Unreadable
/// answer becomes one with no exit code, no args and its message alone as stderr; a GitError comes back
/// unchanged.
impl From<TreeWithPathsAnswerError> for GitError {
    fn from(error: TreeWithPathsAnswerError) -> GitError {
        match error {
            TreeWithPathsAnswerError::Refused(refusal) => GitError::refusal(Vec::new(), refusal.to_string()),
            TreeWithPathsAnswerError::Unreadable { message } => GitError::refusal(Vec::new(), message),
            TreeWithPathsAnswerError::Git(error) => error,
        }
    }
}

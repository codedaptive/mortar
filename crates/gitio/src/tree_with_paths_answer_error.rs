//! TreeWithPathsAnswerError: how Git::tree_with_paths_answered fails.

use crate::{GitError, TreeWithPathsRefusal};

/// A refusal of the paths, an answer from git that ccvcslib could not use, or git's own failure; the three never share
/// a shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeWithPathsAnswerError {
    /// ccvcslib refused the paths before writing anything.
    Refused(TreeWithPathsRefusal),
    /// ccvcslib could not use what git answered: a failure ccvcslib made itself, with no exit code. `message` is
    /// ccvcslib's words.
    Unreadable { message: String },
    /// git failed with an exit code, was killed by a signal, or could not be run.
    Git(GitError),
}

impl std::error::Error for TreeWithPathsAnswerError {}

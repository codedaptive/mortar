//! TreeWithPathsAnswerError: how Git::tree_with_paths_answered fails.

use crate::{GitError, TreeWithPathsRefusal};

/// A refusal of the paths, an answer from git that ccvcslib could not use, or git's own failure; the three never share
/// a shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeWithPathsAnswerError {
    /// ccvcslib refused the paths before writing anything.
    Refused(TreeWithPathsRefusal),
    /// What git answered could not be used: a failure ccvcslib made with no exit code and a message starting with
    /// one of tree_with_paths_answer_from_vcs.rs's UNREADABLE_STARTS, or a tree id ccvcslib gave that Oid::parse
    /// refuses. `message` is ccvcslib's words, or Oid::parse's refusal.
    Unreadable { message: String },
    /// git failed with an exit code, was killed by a signal, or could not be run.
    Git(GitError),
}

impl std::error::Error for TreeWithPathsAnswerError {}

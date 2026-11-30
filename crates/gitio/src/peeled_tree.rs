//! peeled_tree: the tree a tree-ish id names, read from ccvcslib's question 59 (`tree_with_paths`) asked with no
//! paths, for the ccvcslib questions that take only a tree id.

use crate::GitError;
use ccvcslib::{Revision, TreeWithPathsOutcome, VcsError};

/// Question 59's answer to `tree_with_paths(folder, id, id, &[])` as the tree to ask with. With no paths ccvcslib runs
/// `read-tree` of `id` into a temporary index, `update-index` with no input (which changes nothing) and `write-tree`,
/// so any tree-ish git's read-tree takes (a commit, an annotated tag, a tree) answers its tree, and an id that names
/// none is git's own read-tree failure, kept as GitError::from reads it. Refused needs a path, so with none it is a
/// refusal naming the unexpected answer.
pub(crate) fn peeled_tree(answer: Result<TreeWithPathsOutcome, VcsError>) -> Result<Revision, GitError> {
    match answer {
        Ok(TreeWithPathsOutcome::Tree(tree)) => Ok(tree),
        Ok(TreeWithPathsOutcome::Refused(refusal)) => {
            Err(GitError::refusal(Vec::new(), format!("tree_with_paths refused with no paths: {refusal:?}")))
        }
        Err(error) => Err(GitError::from(error)),
    }
}

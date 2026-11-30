//! set_index_paths: set a folder's own index entries for some paths to a tree's, leaving every other entry as staged.
//! No unit test: it only runs git and holds no decision of its own. The integration
//! tests in tests/snapshot/commit_paths_cases.rs cover it through commit_paths_with_hooks:
//! commit_paths_added_changed_deleted_and_explicit_excluded_files (the named paths staged as the commit has them,
//! a deleted one removed) and commit_paths_preserves_unnamed_worktree_and_index_edits (other staged content kept).

use gitio::{Git, GitError, IndexTreeError, Oid, TreeWithPathsAnswerError};
use std::path::{Path, PathBuf};

/// Reads the tree the index of `folder` holds, takes each of `paths` from `tree` into it (a path `tree` lacks is
/// removed) and sets the index to the result. The worktree is not touched. index_tree's refusals pass through;
/// a refusal or an unreadable answer of tree_with_paths_answered, or a failed set_index, is Git: a refusal or an
/// unreadable answer as a GitError with no args and no exit code, carrying its text.
pub(crate) fn set_index_paths(git: &Git, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), IndexTreeError> {
    let index = git.index_tree(folder)?;
    let merged = git.tree_with_paths_answered(&index, tree, paths).map_err(|error| {
        IndexTreeError::Git(match error {
            TreeWithPathsAnswerError::Refused(refusal) => GitError::refusal(Vec::new(), refusal.to_string()),
            TreeWithPathsAnswerError::Unreadable { message } => GitError::refusal(Vec::new(), message),
            TreeWithPathsAnswerError::Git(error) => error,
        })
    })?;
    git.set_index(folder, &merged).map_err(IndexTreeError::Git)
}

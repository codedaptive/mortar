//! Git::status_paths: a folder's changed, untracked and conflicted paths. It asks ccvcslib's question 36
//! (`working_copy_changes`) in the folder and converts the answer into StatusPaths
//! (status_paths_from_changes_tests.rs).

use crate::{Git, GitError, StatusPaths};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// The paths of the working copy `folder` is in that differ from its HEAD, relative to the working copy's top:
    /// changed (in the index or the files; a rename as its old path deleted and its new path added), untracked (each
    /// file named) and conflicted, each in git's order. Ignored files are left out; a clean folder gives three empty
    /// lists.
    pub fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        Ok(GitVcs::default().working_copy_changes(folder)?.into())
    }
}

//! Git::sparse_list: the folders a sparse folder holds. It asks ccvcslib's question 37 (`partial_paths`) in the
//! folder and returns its answer unchanged.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

impl Git {
    /// The cone folders of `folder`, a sparse worktree of this repository, in git's (sorted) order; an empty cone is
    /// no paths. A folder that is not sparse is git's error (code 128); one whose patterns are not cone mode is an
    /// error with no code ("not cone mode").
    pub fn sparse_list(&self, folder: &Path) -> Result<Vec<PathBuf>, GitError> {
        Ok(GitVcs::default().partial_paths(folder)?)
    }
}

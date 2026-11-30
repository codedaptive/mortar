//! Git::sparse_add: widen a folder's sparse paths. It asks ccvcslib's question 66 (`add_paths`) in the folder.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Adds `paths` (whole folders) to the cone of `folder`, a sparse worktree of this repository, and fills them; no
    /// paths adds nothing. A folder that is not sparse is git's error. A path that is empty, holds a line break (`\n`
    /// or `\r`) or a NUL, or starts with `-` is an error before git runs.
    pub fn sparse_add(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        Ok(GitVcs::default().add_paths(folder, paths)?)
    }
}

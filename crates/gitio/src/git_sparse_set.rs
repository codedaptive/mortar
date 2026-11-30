//! Git::sparse_set: set a folder's sparse paths and fill them. It asks ccvcslib's question 66 (`choose_paths`) in
//! the folder.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Makes `folder` (a worktree of this repository) hold only `paths` (cone mode: whole folders, plus the files at
    /// the top), then writes what that set covers. A path that is empty, holds a line break (`\n` or `\r`) or a NUL,
    /// or starts with `-` is an error before git runs.
    pub fn sparse_set(&self, folder: &Path, paths: &[String]) -> Result<(), GitError> {
        Ok(GitVcs::default().choose_paths(folder, paths)?)
    }
}

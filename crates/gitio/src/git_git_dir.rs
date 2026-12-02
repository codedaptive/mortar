//! Git::git_dir: a folder's own git directory. It asks ccvcslib's question 34 (`own_store`) in `folder`; on Windows
//! the answer is in Windows' form (windows_form). join's tests/join_rit/caller.rs (the `caller` helper the restore
//! tests run) checks that it answers the common git directory for the main folder. Folders, join and cli also call it
//! to find a folder's own records.

use crate::windows_form::windows_form;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};

impl Git {
    /// The absolute path of `folder`'s git directory: the main worktree's `.git`, or a linked worktree's own
    /// `.git/worktrees/<name>`. On Windows a backslash for each forward slash.
    pub fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError> {
        Ok(windows_form(GitVcs::default().own_store(folder)?))
    }
}

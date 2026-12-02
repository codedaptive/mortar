//! Git::toplevel: the top folder of the worktree. It asks ccvcslib's question 8 (`working_copy_root`) in the
//! repository; on Windows the answer is in Windows' form (windows_form). It only asks git, so it has no unit tests;
//! its callers' integration tests reach it.

use crate::windows_form::windows_form;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;

impl Git {
    /// The absolute path of the top of the worktree `repo` is in; on Windows a backslash for each forward slash.
    pub fn toplevel(&self) -> Result<PathBuf, GitError> {
        Ok(windows_form(GitVcs::default().working_copy_root(&self.repo)?))
    }
}

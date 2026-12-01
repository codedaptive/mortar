//! Git::toplevel: the top folder of the worktree. It asks ccvcslib's question 8 (`working_copy_root`) in the
//! repository; the answer needs no conversion. It only asks git, so it has no unit tests; its callers' integration
//! tests reach it.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;

impl Git {
    /// The absolute path of the top of the worktree `repo` is in.
    pub fn toplevel(&self) -> Result<PathBuf, GitError> {
        Ok(GitVcs::default().working_copy_root(&self.repo)?)
    }
}

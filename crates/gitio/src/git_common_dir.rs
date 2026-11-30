//! Git::common_dir: the repository's shared git directory. It asks ccvcslib's question 7 (`shared_store`) in the
//! repository and canonicalizes the answer. tests/typed/worktrees.rs covers it: the main repository's .git from inside
//! a linked worktree and from the main one.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;

impl Git {
    /// The absolute, symlink-free path of the git directory every worktree of the repository shares. ccvcslib joins
    /// git's relative `.git` onto `repo` as given, so the answer is canonicalized: that resolves `..` and symlinks the
    /// way git's own absolute paths do, so it compares equal to `git_dir`'s answer for the main worktree. A path that
    /// cannot be canonicalized is an error with no code naming it.
    pub fn common_dir(&self) -> Result<PathBuf, GitError> {
        let shared = GitVcs::default().shared_store(&self.repo)?;
        shared
            .canonicalize()
            .map_err(|error| GitError::refusal(Vec::new(), format!("cannot resolve {shared:?}: {error}")))
    }
}

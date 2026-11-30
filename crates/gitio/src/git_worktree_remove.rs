//! Git::worktree_remove: remove a worktree and its folder. It asks ccvcslib's question 67 (`remove_working_copy`)
//! in the repository.

use crate::path_from_repo::path_from_repo;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Removes the worktree at `path` and deletes its folder. Without `force` git refuses a worktree with changes or
    /// untracked files, and a worktree added by `worktree_add` counts as changed until it is filled; whether to force
    /// is the caller's choice. A relative `path` is taken from this Git's repository folder; an empty one, or one
    /// that is not UTF-8, is an error before git runs.
    pub fn worktree_remove(&self, path: &Path, force: bool) -> Result<(), GitError> {
        // An empty path goes to question 67 as it is, which refuses it; joined, it would name the repository itself.
        let target = if path.as_os_str().is_empty() { path.to_path_buf() } else { path_from_repo(&self.repo, path) };
        Ok(GitVcs::default().remove_working_copy(&self.repo, &target, force)?)
    }
}

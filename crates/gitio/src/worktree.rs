//! Worktree: one entry of a repository's worktree list. A declaration only; worktrees_from_siblings_tests exercises
//! it.

use crate::Oid;
use std::path::PathBuf;

/// A worktree of a repository, as Git::worktree_list describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worktree {
    /// The worktree's folder, as git printed it.
    pub path: PathBuf,
    /// The commit checked out; None for a bare repository, which has no HEAD.
    pub head: Option<Oid>,
    /// The full branch name checked out, such as `refs/heads/main`; None when detached or bare.
    pub branch: Option<String>,
    /// The shared store with no working copy: no commit and no branch.
    pub bare: bool,
    /// No branch checked out: a commit with no branch, or a bare repository.
    pub detached: bool,
    /// Git's lock marker is present: locked against removal and pruning. The main worktree is never locked.
    pub locked: bool,
    /// Its folder is gone from disk.
    pub prunable: bool,
}

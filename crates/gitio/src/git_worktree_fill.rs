//! Git::worktree_fill: write every file of a worktree's commit into its folder. It asks ccvcslib's question 65
//! (`fill_working_copy`) in the folder.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// Fills `folder` (a worktree of this repository, such as one worktree_add left empty) with every file of its
    /// HEAD commit, whatever sparse settings apply (they stay as they are), so `status` there shows nothing. Fill only
    /// an empty worktree from worktree_add: local edits to tracked files are overwritten with the commit's, not
    /// refused. A missing folder means git never starts: an error with no code, stderr "git could not be run".
    pub fn worktree_fill(&self, folder: &Path) -> Result<(), GitError> {
        Ok(GitVcs::default().fill_working_copy(folder)?)
    }
}

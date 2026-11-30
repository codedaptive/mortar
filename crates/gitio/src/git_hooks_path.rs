//! Git::hooks_path: the folder git runs this repository's hooks from. It asks ccvcslib's question 47
//! (`hooks_folder`) in the repository and answers its `folder`. It only converts, so it has no unit tests;
//! tests/typed/commit_hooks.rs reaches it through Git::commit_hooks (relative_hooks_path_from_root and
//! relative_hooks_path_from_subfolder).

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};
use std::path::PathBuf;

impl Git {
    /// The absolute hooks folder for `repo`: the common dir's `hooks` unless core.hooksPath sets another; a relative
    /// core.hooksPath is resolved against the top of the worktree `repo` is in (a bare repository: its git dir).
    pub fn hooks_path(&self) -> Result<PathBuf, GitError> {
        Ok(GitVcs::default().hooks_folder(&self.repo)?.folder)
    }
}

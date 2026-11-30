//! path_from_repo: a path Git::worktree_add or Git::worktree_remove is given, as the absolute path ccvcslib's
//! questions 64 and 67 are given.

use std::path::{Path, PathBuf};

/// `path` unchanged when absolute, else joined onto `repo`: a relative path names a folder under the repository, as
/// `git -C <repo> worktree` resolves it, where ccvcslib would resolve it against the process's current folder.
pub(crate) fn path_from_repo(repo: &Path, path: &Path) -> PathBuf {
    // Path::join answers an absolute `path` itself, unchanged.
    repo.join(path)
}

//! Where a folder's record lives inside its git dir.

use std::path::{Path, PathBuf};

/// `<git_dir>/wuji-folder.json`; each worktree has its own git dir, so each folder its own record.
pub fn record_path(git_dir: &Path) -> PathBuf {
    git_dir.join("wuji-folder.json")
}

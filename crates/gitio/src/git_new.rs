//! Git::new: the Git for one repository folder.

use crate::Git;
use std::path::PathBuf;

impl Git {
    /// Git for `repo`.
    pub fn new(repo: impl Into<PathBuf>) -> Git {
        Git { repo: repo.into() }
    }
}

//! Git: one repository's folder.

use std::path::PathBuf;

/// One repository's folder. Every operation asks ccvcslib in `repo`.
#[derive(Clone, Debug)]
pub struct Git {
    /// The repository directory, the folder each ccvcslib call works in.
    pub repo: PathBuf,
}

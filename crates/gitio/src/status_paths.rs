//! StatusPaths: the paths of a folder that differ from its HEAD, by kind. A declaration only;
//! status_paths_from_changes_tests exercises it.

use std::path::PathBuf;

/// A working copy's changed, untracked and conflicted paths, relative to its top, each list in git's order. Ignored
/// files are in none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusPaths {
    /// Paths changed in the index or the files (added, modified, deleted); a rename shows as its old path deleted and
    /// its new path added, each in its own place in git's order.
    pub changed: Vec<PathBuf>,
    /// Files git does not track, each named (never only their folder), except an untracked nested repository, which
    /// is its one folder entry, as git lists it.
    pub untracked: Vec<PathBuf>,
    /// Paths left unmerged in the index.
    pub conflicted: Vec<PathBuf>,
}

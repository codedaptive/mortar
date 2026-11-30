//! paths_from_changes: ccvcslib's answer to question 2 (`changed_between`) as the paths Git::changed_files returns.

use ccvcslib::ChangedPath;
use std::path::PathBuf;

/// Each changed path in order, whatever its kind. changed_between runs with renames off, so a moved file comes as
/// its old path deleted and its new path added, and both are listed.
pub(crate) fn paths_from_changes(changes: Vec<ChangedPath>) -> Vec<PathBuf> {
    changes.into_iter().map(|change| PathBuf::from(change.path)).collect()
}

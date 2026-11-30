//! StatusPaths from WorkingCopyChanges: ccvcslib's answer to question 36 (`working_copy_changes`) as the paths
//! Git::status_paths returns (status_paths_from_changes_tests.rs).

use crate::StatusPaths;
use ccvcslib::WorkingCopyChanges;

impl From<WorkingCopyChanges> for StatusPaths {
    /// Each list moved across unchanged, in the order given.
    fn from(changes: WorkingCopyChanges) -> StatusPaths {
        StatusPaths {
            changed: changes.changed,
            untracked: changes.untracked,
            conflicted: changes.conflicted,
        }
    }
}

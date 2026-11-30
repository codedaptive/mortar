//! folder_saved_state: whether a folder's files equal the target's last snapshot, with the caller's excludes as
//! folder names.
//! No unit test: it only calls saved_state_of with Excludes::Folders; folder_excludes_tests covers the excludes it
//! passes. The integration test is
//! tests/snapshot/forms_excludes.rs::folder_saved_state_uses_the_same_excludes_and_reports_refusals_before_and_after_snapshot.

use crate::excludes::Excludes;
use crate::saved_state_of::saved_state_of;
use crate::{SavedState, SnapshotError, SnapshotTarget};
use std::path::Path;

/// saved_state for the folder forms: whether `folder`'s tree, built as snapshot_folder builds it (the built-in
/// folders and each folder named in `extra_folders` left out at any depth, each refused file as its one exact
/// path), equals the tree of the target's snapshot ref, and each new file the size cap left out of that tree.
/// `saved` is false when the trees differ or there is no snapshot yet; `refused` is reported whether or not the
/// folder is saved. The caller passes the folders and the size cap it snapshots with; any other pair can make the
/// trees differ. Built without a formatter; writes tree objects but moves no ref and appends no op record.
pub fn folder_saved_state(
    folder: &Path,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError> {
    saved_state_of(folder, target, Excludes::Folders(extra_folders), size_cap)
}

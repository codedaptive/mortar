//! snapshot_folder: save a folder's files as a commit on the target's snapshot ref, with no formatter, with the
//! caller's excludes as folder names.
//! No unit test: it only calls snapshot_folder_formatted with no formatter. The integration tests are in
//! tests/snapshot/forms_excludes.rs: snapshot_folder_excludes_folder_names_and_exact_refused_paths_without_touching_index
//! and folder_saved_state_uses_the_same_excludes_and_reports_refusals_before_and_after_snapshot.

use crate::snapshot_folder_formatted::snapshot_folder_formatted;
use crate::{SnapshotError, SnapshotOutcome, SnapshotTarget};
use std::path::Path;

/// snapshot_folder_formatted with no formatter: saves `folder`'s files, minus the built-in folders, each folder
/// named in `extra_folders` at any depth and each new file over `size_cap` bytes, on the target's snapshot ref,
/// under the same rules and errors. The outcome's formatted is None.
pub fn snapshot_folder(
    folder: &Path,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SnapshotOutcome, SnapshotError> {
    snapshot_folder_formatted(folder, target, extra_folders, size_cap, None)
}

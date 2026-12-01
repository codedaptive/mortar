//! snapshot_folder: save a folder's files as a commit on the target's snapshot ref, with no formatter, with the
//! caller's excludes as folder names.
//! No unit test: it only calls snapshot_folder_formatted with no formatter. Its integration cases are those
//! take_snapshot's header lists that need no formatter (tests/snapshot/lifecycle.rs, race.rs, caps.rs, attempts.rs),
//! and the folder-name cases in tests/snapshot/forms_excludes.rs.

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

//! snapshot_folder_formatted: run the caller's formatter over a folder's changed files, then save the folder's files
//! as a commit on the target's snapshot ref, with the caller's excludes as folder names.
//! No unit test: it only calls take_snapshot with Excludes::Folders; folder_excludes_tests covers the excludes it
//! passes. The integration test is
//! tests/snapshot/forms_excludes.rs::snapshot_folder_formatted_formats_changes_but_not_excluded_folder_files.

use crate::excludes::Excludes;
use crate::take_snapshot::take_snapshot;
use crate::{Formatter, SnapshotError, SnapshotOutcome, SnapshotTarget};
use std::path::Path;

/// Runs `formatter` over `folder`'s changed files, then saves `folder`'s files as a commit on the target's snapshot
/// ref, leaving out each folder named in `extra_folders` at any depth with everything under it (a file of that name
/// is kept), the built-in folders target, node_modules and .build likewise, and each new file (not in HEAD) over
/// `size_cap` bytes, listed in refused and left out as its one exact path. Otherwise as snapshot_formatted: the
/// ref, parents, formatter run, written-false answer and errors are the same.
pub fn snapshot_folder_formatted(
    folder: &Path,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
    formatter: Option<&Formatter>,
) -> Result<SnapshotOutcome, SnapshotError> {
    take_snapshot(folder, target, Excludes::Folders(extra_folders), size_cap, formatter)
}

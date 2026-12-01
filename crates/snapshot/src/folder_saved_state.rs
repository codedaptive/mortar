//! folder_saved_state: whether a folder's files equal the target's last snapshot, with the folder's tree (built
//! without a formatter) and the files the size cap refused, with the caller's excludes as folder names.
//! No unit test: it only calls saved_state_of; folder_excludes_tests covers the excludes it passes.
//! The integration tests in tests/snapshot, in a throwaway repository, read it before and after a snapshot
//! (lifecycle.rs, caps.rs, attempts.rs, sizing_edges.rs, sparse_excludes.rs, formatter.rs, forms_excludes.rs), and
//! directly in tests/snapshot/saved_state_cases.rs:
//! - no snapshot yet: saved false, and tree is the tree the next snapshot of the unchanged folder records;
//! - saved true after a snapshot, and tree is the snapshot ref's tree;
//! - a new over-cap file: saved true, refused names that file with its size and the cap, and tree is still the
//!   ref's tree, without that file;
//! - a change: saved false, with refused still listed, and tree differs from the ref's; a fresh snapshot then
//!   records that tree.

use crate::saved_state_of::saved_state_of;
use crate::{SavedState, SnapshotError, SnapshotTarget};
use std::path::Path;

/// Whether `folder`'s tree, built as snapshot_folder builds it (the built-in folders and each folder named in
/// `extra_folders` left out at any depth, each refused file as its one exact path), equals the tree of the target's
/// snapshot ref (snapshot_ref_name), and each new file the size cap left out of that tree. `saved` is false when the
/// trees differ or there is no snapshot yet; `refused` is reported whether or not the folder is saved. Every run uses
/// git from PATH in `folder`, which must be the folder's top. The caller passes the folders and the size cap it
/// snapshots with; any other pair can make the trees differ.
///
/// It returns the tree it built as `tree`, built without a formatter (snapshot_folder_formatted runs one first, so
/// with a formatter its tree can differ). Writes tree objects (folder_tree does, through gitio's
/// snapshot_tree_excluding) but moves no ref and appends no op record. Its readers are the callers that must know
/// whether a folder's work is kept (the cli's commands); folders' remove takes `saved` and the refused paths from its
/// caller and refuses unless `saved` is true and no file was refused. That rule is not applied here.
pub fn folder_saved_state(
    folder: &Path,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError> {
    saved_state_of(folder, target, extra_folders, size_cap)
}

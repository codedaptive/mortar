//! saved_state_of: whether a folder's files equal the target's last snapshot, with the folder's tree (built without
//! a formatter) and the files the size cap refused; the body of folder_saved_state.
//! No unit test: it only runs git, reads file sizes and composes decide_snapshot and folder_tree's cap decisions
//! (cap_candidates, cap_refusals, folder_excludes, cap_mismatch), which have their own tests. Its integration cases
//! run through folder_saved_state; folder_saved_state.rs lists them.

use crate::decide_snapshot::decide_snapshot;
use crate::folder_tree::folder_tree;
use crate::read_previous_snapshot::read_previous_snapshot;
use crate::snapshot_decision::SnapshotDecision;
use crate::snapshot_ref_name::snapshot_ref_name;
use crate::{SavedState, SnapshotError, SnapshotTarget};
use gitio::Git;
use std::path::Path;

/// Whether `folder`'s tree, built with `extra_folders` as folder_tree builds it, equals the tree of the target's
/// snapshot ref (snapshot_ref_name), and each new file the size cap left out of that tree. `saved` is false when
/// the trees differ or there is no snapshot yet; `refused` is reported whether or not the folder is saved. Every
/// run uses git from PATH in `folder`, which must be the folder's top. It returns the tree it built as `tree`,
/// built without a formatter. Writes tree objects but moves no ref and appends no op record.
pub(crate) fn saved_state_of(
    folder: &Path,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SavedState, SnapshotError> {
    let git = Git::new(folder);
    let refname = snapshot_ref_name(target)?;
    let (_, tree, refused) = folder_tree(&git, folder, extra_folders, size_cap)?;
    let previous = read_previous_snapshot(&git, &refname)?;
    let saved = matches!(decide_snapshot(&tree, previous.as_ref()), SnapshotDecision::Unchanged(_));
    Ok(SavedState { saved, tree, refused })
}

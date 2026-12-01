//! read_previous_snapshot: the commit a snapshot ref names, and its tree.
//! No unit test: it only runs git and holds no decision. The integration tests in tests/snapshot/lifecycle.rs cover
//! it through snapshot_folder and folder_saved_state, in a throwaway repository:
//! - an absent ref reads as None: folder_saved_state's saved is false before any snapshot, and the first snapshot's
//!   parents are [HEAD] and its op-log move has no old value;
//! - a ref at a snapshot commit reads as that commit and its tree: an unchanged snapshot returns the first
//!   snapshot's commit and tree, and the next snapshot's parents are [HEAD, first].

use crate::previous_snapshot::PreviousSnapshot;
use crate::SnapshotError;
use gitio::Git;

/// None when `refname` does not exist; otherwise the commit it names and that commit's tree.
pub(crate) fn read_previous_snapshot(git: &Git, refname: &str) -> Result<Option<PreviousSnapshot>, SnapshotError> {
    let Some(commit) = git.read_ref(refname).map_err(SnapshotError::Git)? else {
        return Ok(None);
    };
    let tree = git.commit_info(&commit).map_err(SnapshotError::Git)?.tree;
    Ok(Some(PreviousSnapshot { commit, tree }))
}

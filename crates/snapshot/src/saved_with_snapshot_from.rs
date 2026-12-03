//! saved_with_snapshot_from: the answer save_snapshot_onto gives on either Ok path, for save and save_from_snapshot.

use crate::{SaveOutcome, SavedPath, SavedWithSnapshot, SnapshotOutcome};
use gitio::Oid;
use oplog::ChangeId;

/// The save's outcome for `commit` (the commit written, or HEAD as found when `written` is false) with `snap`'s tree
/// and refused list and the `saved` list (empty when `written` is false). `snap.commit`, `snap.written` and
/// `snap.formatted` are not part of it.
pub(crate) fn saved_with_snapshot_from(
    snap: SnapshotOutcome,
    commit: Oid,
    written: bool,
    change_id: Option<ChangeId>,
    saved: Vec<SavedPath>,
) -> SavedWithSnapshot {
    SavedWithSnapshot {
        outcome: SaveOutcome { commit, tree: snap.tree, written, change_id, refused: snap.refused, saved },
    }
}

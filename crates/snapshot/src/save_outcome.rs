//! SaveOutcome: what a save_with_hooks call left behind, and the `outcome` field of a save_from_snapshot_with_hooks
//! answer. A declaration only; saved_with_snapshot_from_tests builds it. The save integration tests read it in
//! tests/snapshot/save_cases.rs and save_repair.rs (save_with_hooks.rs's header lists their cases).

use crate::RefusedFile;
use gitio::Oid;
use oplog::ChangeId;

/// The folder's HEAD commit after the call, the saved tree, whether this call wrote that commit and moved the
/// branch to it (false: the tree equalled HEAD's, no commit was written and the branch did not move, the index is
/// set to HEAD's tree, `commit` is HEAD as found and `change_id` is None), the change ID the written commit
/// carries, and the snapshot's refused list passed through: each new file over the size cap left out of the tree,
/// with its size and the cap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOutcome {
    pub commit: Oid,
    pub tree: Oid,
    pub written: bool,
    pub change_id: Option<ChangeId>,
    pub refused: Vec<RefusedFile>,
}

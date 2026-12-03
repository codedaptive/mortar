//! SaveOutcome: what a save call left behind, and the `outcome` field of a save_from_snapshot answer. A declaration
//! only; saved_with_snapshot_from_tests builds it. The save integration tests read it in tests/snapshot/save_cases.rs,
//! save_repair.rs, forms_save.rs and save_rule_cases.rs (save.rs's header lists their cases).

use crate::{RefusedFile, SavedPath};
use gitio::Oid;
use oplog::ChangeId;

/// The folder's HEAD commit after the call, the saved tree, whether this call wrote that commit and moved the
/// branch to it (false: the tree equalled HEAD's, no commit was written and the branch did not move, the index is
/// set to HEAD's tree, `commit` is HEAD as found, `change_id` is None and `saved` is empty), the change ID the
/// written commit carries, the snapshot's refused list passed through: each new file over the size cap left out of
/// the tree, with its size and the cap; and the saved list: each path the written commit's tree changes against its
/// parent's, with how, in path order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOutcome {
    pub commit: Oid,
    pub tree: Oid,
    pub written: bool,
    pub change_id: Option<ChangeId>,
    pub refused: Vec<RefusedFile>,
    pub saved: Vec<SavedPath>,
}

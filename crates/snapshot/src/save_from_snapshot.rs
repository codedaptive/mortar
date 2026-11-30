//! save_from_snapshot: save for a caller that has already taken the folder's snapshot, so the folder is not
//! snapshotted a second time under the same lock. Its body is save_from_snapshot_through with hooked_save_commit as
//! the hook step.
//! No unit test: it runs git and the hooks and holds no decision of its own; save_message, save_head and
//! save_snapshot_onto's decisions have their tests.
//! The integration tests in tests/snapshot/forms_save.rs, in a throwaway repository, cover:
//! - a changed snapshot is saved with parent `built_on`, the snapshot's tree, no second snapshot and the snapshot
//!   ref left where the caller's snapshot put it: save_from_snapshot_uses_captured_tree_without_resnapshotting;
//! - a refusing pre-commit stops the save and leaves the branch:
//!   save_from_snapshot_refusing_pre_commit_leaves_branch.
//!
//! The commit-msg and trailer cases run through save (save.rs).

use crate::hooked_save_commit::hooked_save_commit;
use crate::save_from_snapshot_through::save_from_snapshot_through;
use crate::{SaveError, SavedWithSnapshot, SnapshotOutcome, SnapshotTarget};
use gitio::Oid;
use std::path::Path;

/// Saves `folder`'s files from `snap` as save does, with `snap` in place of its snapshot step, and otherwise as
/// save_from_snapshot_with_hooks does: `built_on` is the HEAD the snapshot's tree was built on, read by the caller
/// under the same lock, the commit's parent and the source of the change ID; a branch no longer at `built_on` is
/// BranchMoved. The commit is made by Git::commit_with_hooks, and made again with the Mortar trailers when
/// commit-msg dropped or changed them. Every run uses git from PATH in `folder`, which must be the folder's top.
///
/// Errors: HookRefused when a hook refuses: no commit was written, no branch moved, no op was logged and the
/// folder's index is as it was. Every other error is Snapshot, as save_from_snapshot_with_hooks names them. The
/// caller holds the lock and runs oplog::recover.
pub fn save_from_snapshot(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    built_on: &Oid,
    snap: SnapshotOutcome,
) -> Result<SavedWithSnapshot, SaveError> {
    save_from_snapshot_through(folder, target, sentence, built_on, snap, hooked_save_commit)
}

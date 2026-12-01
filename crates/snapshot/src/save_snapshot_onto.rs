//! save_snapshot_onto: everything a save does after its snapshot is in hand: build the message, commit the
//! snapshot's tree onto the commit it was built on through hooked_save_commit, move the branch through the op log and
//! set the folder's index. save and save_from_snapshot both end here.
//! No unit test: it runs git and appends to the op log, and holds no decision of its own; save_unchanged,
//! save_change_id, save_trailers, save_op, save_from_apply, saved_with_snapshot_from are its
//! decisions and have their tests. The integration cases are listed in save.rs and save_from_snapshot.rs.

use crate::hooked_save_commit::hooked_save_commit;
use crate::save_change_id::save_change_id;
use crate::save_from_apply::save_from_apply;
use crate::save_op::save_op;
use crate::save_trailers::save_trailers;
use crate::save_unchanged::save_unchanged;
use crate::saved_with_snapshot_from::saved_with_snapshot_from;
use crate::{SaveError, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget};
use gitio::{Git, Oid};
use oplog::{apply, new_change_id, new_op_id, read_mortar_trailers, unix_now};

/// Saves `snap`'s tree as a commit on `head`'s branch with `subject` and the Mortar trailers. `git` is rooted at the
/// folder (`git.repo`). `head` is save_head's (branch, HEAD as read now); `built_on` is the commit `snap` was taken
/// on, and is the commit's parent, the source of the change ID and the op's old value. A tree equal to `built_on`'s
/// with HEAD still at `built_on` writes no commit and sets the folder's index to that tree; otherwise the commit is
/// written and the branch moves from `built_on` through one op log entry, which refuses with BranchMoved when the
/// branch is not at `built_on`, and the index is set to the saved tree.
///
/// The commit runs through hooked_save_commit on the written shape only, after the message (`subject` with the
/// Mortar trailers) is built, with the snapshot's tree, `built_on` as the parent, that message and the trailer pairs.
/// Its HookRefused is returned as it is, with no branch moved, no save op logged and the index as it was. The
/// unchanged shape runs no hook. Errors are the Snapshot errors save names from after its snapshot step, then
/// HookRefused.
pub(crate) fn save_snapshot_onto(
    git: &Git,
    target: &SnapshotTarget,
    subject: &str,
    head: (String, Oid),
    built_on: Oid,
    snap: SnapshotOutcome,
) -> Result<SavedWithSnapshot, SaveError> {
    let folder = &git.repo;
    let (branch, head_now) = head;
    let info = git.commit_info(&built_on).map_err(SnapshotError::Git)?;
    if let Some(index_tree) = save_unchanged(&snap.tree, &info.tree, head_now != built_on) {
        git.set_index(folder, &index_tree)
            .map_err(|error| SnapshotError::IndexNotSet { commit: built_on.clone(), error })?;
        return Ok(saved_with_snapshot_from(snap, built_on, false, None));
    }
    let trailers = read_mortar_trailers(git, &info.message).map_err(SnapshotError::Trailers)?;
    let change_id = match save_change_id(&built_on, &trailers, target)? {
        Some(id) => id,
        None => new_change_id().map_err(SnapshotError::ChangeId)?,
    };
    let pairs = save_trailers(&change_id, target);
    let message = git.with_trailers(subject, &pairs).map_err(SnapshotError::Git)?;
    let commit = hooked_save_commit(git, &snap.tree, &built_on, message, &pairs)?;
    let common = git.common_dir().map_err(SnapshotError::Git)?;
    let op = save_op(&branch, &built_on, &commit, &target.actor, new_op_id(), unix_now());
    save_from_apply(apply(git, &common, &op).map_err(SnapshotError::Oplog)?)?;
    git.set_index(folder, &snap.tree)
        .map_err(|error| SnapshotError::IndexNotSet { commit: commit.clone(), error })?;
    Ok(saved_with_snapshot_from(snap, commit, true, Some(change_id)))
}

//! save_snapshot_onto: everything a save does after its snapshot is in hand: check the changed paths against the
//! save rule, build the message, commit the snapshot's tree onto the commit it was built on through
//! hooked_save_commit, move the branch through the op log and set the folder's index. save and save_from_snapshot
//! both end here.
//! No unit test: it runs git and appends to the op log, and holds no decision of its own; save_unchanged,
//! save_change_id, save_trailers, save_op, save_from_apply, saved_with_snapshot_from, refused_paths and saved_list
//! (through saved_paths) are its decisions and have their tests. The integration cases are listed in save.rs and
//! save_from_snapshot.rs.

use crate::hooked_save_commit::hooked_save_commit;
use crate::refused_paths::refused_paths;
use crate::save_change_id::save_change_id;
use crate::save_from_apply::save_from_apply;
use crate::save_op::save_op;
use crate::save_trailers::save_trailers;
use crate::save_unchanged::save_unchanged;
use crate::saved_paths::saved_paths;
use crate::saved_with_snapshot_from::saved_with_snapshot_from;
use crate::{SaveError, SaveRule, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget};
use gitio::{Git, Oid};
use oplog::{apply, new_change_id, new_op_id, read_wuji_trailers, unix_now};

/// Saves `snap`'s tree as a commit on `head`'s branch with `subject` and the Wuji trailers. `git` is rooted at the
/// folder (`git.repo`). `head` is save_head's (branch, HEAD as read now); `built_on` is the commit `snap` was taken
/// on, and is the commit's parent, the source of the change ID and the op's old value. A tree equal to `built_on`'s
/// with HEAD still at `built_on` writes no commit and sets the folder's index to that tree, with an empty saved list;
/// otherwise each path the tree changes against `built_on`'s is checked against `rule` (refused_paths), and any
/// refused path gives PathsRefused before anything is written. Then the commit is written and the branch moves from
/// `built_on` through one op log entry, which refuses with BranchMoved when the branch is not at `built_on`, and the
/// index is set to the saved tree; the outcome's saved list is the checked paths.
///
/// The commit runs through hooked_save_commit on the written shape only, after the message (`subject` with the
/// Wuji trailers) is built, with the snapshot's tree, `built_on` as the parent, that message and the trailer pairs.
/// Its HookRefused is returned as it is, with no branch moved, no save op logged and the index as it was. The
/// unchanged shape runs no check and no hook. Errors are the Snapshot errors save names from after its snapshot step,
/// then PathsRefused and HookRefused.
pub(crate) fn save_snapshot_onto(
    git: &Git,
    target: &SnapshotTarget,
    subject: &str,
    head: (String, Oid),
    built_on: Oid,
    snap: SnapshotOutcome,
    rule: &SaveRule,
) -> Result<SavedWithSnapshot, SaveError> {
    let folder = &git.repo;
    let (branch, head_now) = head;
    let info = git.commit_info(&built_on).map_err(SnapshotError::Git)?;
    if let Some(index_tree) = save_unchanged(&snap.tree, &info.tree, head_now != built_on) {
        git.set_index(folder, &index_tree)
            .map_err(|error| SnapshotError::IndexNotSet { commit: built_on.clone(), error })?;
        return Ok(saved_with_snapshot_from(snap, built_on, false, None, vec![]));
    }
    // The check runs before the commit and the op that moves the branch, so a refused path is PathsRefused even when
    // the branch has also moved (where the op would give BranchMoved).
    let saved = saved_paths(git, &info.tree, &snap.tree)?;
    let refused = refused_paths(rule, &saved);
    if !refused.is_empty() {
        return Err(SaveError::PathsRefused { paths: refused });
    }
    let trailers = read_wuji_trailers(git, &info.message).map_err(SnapshotError::Trailers)?;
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
    Ok(saved_with_snapshot_from(snap, commit, true, Some(change_id), saved))
}

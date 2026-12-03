//! save_from_snapshot: save for a caller that has already taken the folder's snapshot, so the folder is not
//! snapshotted a second time under the same lock. It reads the sentence and HEAD (save_message, save_head) and hands
//! the passed snapshot and the caller's save rule to save_snapshot_onto.
//! No unit test: it runs git and the hooks and holds no decision of its own; save_message, save_head and
//! save_snapshot_onto's decisions have their tests.
//! The integration tests in tests/snapshot, in a throwaway repository, cover:
//! - a changed snapshot is saved with parent `built_on`, the snapshot's tree, HEAD at the saved commit, no second
//!   snapshot and the snapshot ref left where the caller's snapshot put it; a refusing pre-commit stops the save and
//!   leaves the branch: tests/snapshot/forms_save.rs;
//! - a folder unchanged from `built_on` writes no commit and leaves the branch there; a branch moved after the
//!   snapshot gives BranchMoved and leaves the foreign commit and the files alone, on the changed shape and on the
//!   unchanged one, with the index not reset: tests/snapshot/save_from_snapshot_cases.rs;
//! - a path the rule refuses gives PathsRefused, not BranchMoved, when the branch also moved after the snapshot:
//!   tests/snapshot/save_rule_cases.rs.
//!
//! The commit-msg and trailer cases run through save (save.rs).

use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use crate::{SaveError, SaveRule, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget};
use gitio::{Git, Oid};
use std::path::Path;

/// Saves `folder`'s files from `snap` as save does, with `snap` in place of its snapshot step: no second snapshot
/// is taken. `built_on` is the HEAD the snapshot's tree was built on, which the caller reads after
/// snapshot_folder_formatted (or snapshot_folder) returns, under the same lock; it is the commit's parent and the
/// source of the change ID. `rule` is checked as save checks it, against `built_on`'s tree, and the outcome's saved
/// list is as save's. Every run uses git from PATH in `folder`, which must be the folder's top.
///
/// The commit is made by Git::commit_with_hooks, which runs the pre-commit and commit-msg hooks as `git commit`
/// would on `snap`'s tree and the built message; it is made again with Wuji-Change-Id, Wuji-Request and
/// Wuji-Zone added when commit-msg dropped or changed them. A save that writes no commit (the unchanged shape)
/// runs no check and no hook.
///
/// When HEAD is no longer at `built_on`, the branch's op apply refuses with BranchMoved, with the commit written and
/// the branch not moved, and this holds on the unchanged shape too, where the index is never set; a path the check
/// refuses gives PathsRefused instead, since the check runs before the commit. A branch switched
/// to another at the same commit is saved onto, as save does.
///
/// Errors: HookRefused when a hook refuses: no commit was written, no branch moved, no op was logged and the
/// folder's index is as it was. PathsRefused when the check refuses any path, as save gives it. Every other error is
/// Snapshot: BadSentence before anything is read or written;
/// UnbornHead and DetachedHead from HEAD as read now; then save's Snapshot errors after its snapshot step. The
/// caller holds the lock and runs oplog::recover.
pub fn save_from_snapshot(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    built_on: &Oid,
    snap: SnapshotOutcome,
    rule: &SaveRule,
) -> Result<SavedWithSnapshot, SaveError> {
    let git = Git::new(folder);
    let subject = save_message(sentence)?;
    let head = save_head(folder, git.head(folder).map_err(SnapshotError::Git)?)?;
    save_snapshot_onto(&git, target, &subject, head, built_on.clone(), snap, rule)
}

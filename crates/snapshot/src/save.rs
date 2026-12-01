//! save: commit a folder's files on its branch, with the request's change ID and the folder's commit hooks run as
//! `git commit` would, and set its index to them. It reads the sentence and HEAD (save_message, save_head), takes the
//! snapshot (take_snapshot, with no formatter), and hands the rest to save_snapshot_onto with HEAD as the commit the
//! snapshot was built on. The commit's parents are always [HEAD].
//! No unit test: it runs git and the hooks and holds no decision of its own; save_message and save_head are its
//! decisions, and save_snapshot_onto's (save_unchanged, save_change_id, save_trailers, save_op, save_from_apply,
//! saved_with_snapshot_from) and hooked_save_commit's (keeps_save_trailers) are its decisions through them; all have
//! their tests.
//! The integration tests in tests/snapshot, in a throwaway repository, cover:
//! - a save leaves `git status` clean, a first save on a zone tip draws a new change ID and a second save on the
//!   request reuses it, a folder unchanged from HEAD writes no commit and keeps the index at HEAD's tree, a detached
//!   or unborn HEAD is refused with nothing written, and IndexNotSet from a locked index after the branch moved
//!   leaves the files and the old index alone: tests/snapshot/save_cases.rs;
//! - a save after IndexNotSet sets the stale index to HEAD's tree, with no commit, ref or log movement:
//!   tests/snapshot/save_repair.rs;
//! - a branch moved under the save gives BranchMoved: tests/snapshot/save_race.rs;
//! - a refusing pre-commit stopping the save with its name, exit code and output (branch, HEAD, index and commits as
//!   they were, the snapshot its snapshot step wrote kept), and a commit-msg rewrite of the subject as the commit's
//!   message: tests/snapshot/save_cases.rs;
//! - each Mortar trailer once, a folder name in `extra_folders` left out at any depth, a refusing commit-msg stopping
//!   the save with its name, exit code and output, and a commit-msg that drops the trailers still getting each once:
//!   tests/snapshot/forms_save.rs.
//!
//! Not yet covered by an integration test: IndexNotSet from an unchanged save, OpRepeated and ChangeId.

use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use crate::take_snapshot::take_snapshot;
use crate::{SaveError, SaveOutcome, SnapshotError, SnapshotTarget};
use gitio::Git;
use std::path::Path;

/// Saves `folder`'s files as a commit on its branch: `sentence` is the subject, the parent is HEAD, and the
/// trailers are Mortar-Change-Id, Mortar-Request and Mortar-Zone. The change ID is HEAD's when HEAD's
/// Mortar-Request and Mortar-Zone are `target`'s, else a new one. The tree is snapshot_folder's, with the same
/// built-in folders, `extra_folders` (each left out at any depth) and `size_cap`; its refused list is passed
/// through. Every run uses git from PATH in `folder`, which must be the folder's top.
///
/// The snapshot step is the first that writes, and moves the target's snapshot ref as snapshot_folder does (when
/// the tree differs from the last snapshot), even when no commit is then written. A tree equal to HEAD's writes no
/// commit, runs no hook and leaves the branch untouched: written false, HEAD as found, change_id None, and the
/// folder's index set to HEAD's tree, so a save after IndexNotSet repairs the index. Otherwise the commit is made by
/// Git::commit_with_hooks, which runs the pre-commit and commit-msg hooks on the saved tree and the built message
/// and writes the commit with the message commit-msg leaves; when commit-msg dropped or changed Mortar-Change-Id,
/// Mortar-Request or Mortar-Zone, the tree is committed again with them added (hooked_save_commit). The branch then
/// moves through one op log entry and the folder's index is set to the saved tree. The files are never touched.
///
/// Errors: HookRefused when a hook refuses: no save commit was written, no branch moved, no save op was logged and
/// the folder's index is as it was; a snapshot step that wrote keeps its snapshot ref and its op. Every other error
/// is Snapshot: BadSentence before anything is read or written; UnbornHead and DetachedHead before the snapshot runs;
/// snapshot_folder's own errors; then, after the snapshot step, with no commit written and no branch moved: Trailers
/// when HEAD's trailers cannot be read, ChangeIdMissing when HEAD is this request's and zone's but has no change ID,
/// ChangeId when a new ID cannot be drawn; BranchMoved when the branch was not at the HEAD read, and OpRepeated when
/// the op key was already done (in both the commit was written and the branch did not move); IndexNotSet when the
/// index could not be set, after the branch moved (a written save) or with the branch at HEAD (an unchanged one);
/// Git when another git run fails, and Oplog when apply does. The caller holds the lock and runs oplog::recover.
pub fn save(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SaveOutcome, SaveError> {
    let git = Git::new(folder);
    let subject = save_message(sentence)?;
    let (branch, head) = save_head(folder, git.head(folder).map_err(SnapshotError::Git)?)?;
    let snap = take_snapshot(folder, target, extra_folders, size_cap, None)?;
    save_snapshot_onto(&git, target, &subject, (branch, head.clone()), head, snap).map(|saved| saved.outcome)
}

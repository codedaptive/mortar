//! save_with_hooks: commit a folder's files on its branch, with the request's change ID and the folder's commit hooks
//! run as `git commit` would, and set its index to them. The index step runs with no GIT_INDEX_FILE from the caller's
//! env (real_index_git), so it sets the folder's own index. Its body is save_through with run_save_hooks as the hook
//! step: it reads the sentence and HEAD (save_message, save_head), takes the snapshot, and hands the rest to
//! save_snapshot_onto with HEAD as the commit the snapshot was built on. The commit's parents are always [HEAD].
//! No unit test: it runs git and the hooks and holds no decision of its own; save_message and save_head are its
//! decisions, and save_snapshot_onto's (save_unchanged, save_change_id, save_trailers, save_op, save_from_apply,
//! saved_with_snapshot_from and real_index_git) are its decisions through it; all have their tests.
//! The integration tests in tests/snapshot, in a throwaway repository, cover:
//! - a save leaves `git status` clean, in
//!   tests/snapshot/save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id
//!   and, for the retry after IndexNotSet, in
//!   tests/snapshot/save_repair.rs::save_after_real_index_not_set_repairs_stale_real_index_with_no_commit_ref_or_log_movement;
//! - a folder unchanged from HEAD writes no commit, leaves the branch alone and keeps the index at HEAD's tree and
//!   entries: save_cases.rs::unchanged_save_keeps_index_at_heads_tree_and_entries_and_repeat_writes_no_history;
//! - a save after IndexNotSet sets the stale index to HEAD's tree, with no commit, ref or log movement:
//!   save_repair.rs::save_after_real_index_not_set_repairs_stale_real_index_with_no_commit_ref_or_log_movement;
//! - a first save on a zone tip draws a new change ID and a second save on the request reuses it:
//!   save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id;
//! - a detached or unborn HEAD is refused with nothing written:
//!   save_cases.rs::detached_and_unborn_heads_are_named_before_any_snapshot_commit_ref_or_op_is_written;
//! - a branch moved under the save gives BranchMoved:
//!   tests/snapshot/save_race.rs::branch_moved_during_save_is_named_without_overwriting_foreign_head_index_work_or_caller_lock;
//! - IndexNotSet from a locked index after the branch moved leaves the files and the old index alone:
//!   save_cases.rs::real_index_lock_produces_index_not_set_after_logged_branch_move_without_touching_files_or_old_index;
//! - the index step leaves a caller's GIT_INDEX_FILE untouched, after a written save in
//!   save_cases.rs::save_on_zone_tip_draws_a_new_id_leaves_status_clean_and_next_save_reuses_the_requests_id and after
//!   an unchanged one in save_repair.rs::save_after_real_index_not_set_repairs_stale_real_index_with_no_commit_ref_or_log_movement;
//! - a refusing pre-commit stops the save with its output and leaves the branch, index and commits as they were, but
//!   keeps the snapshot its snapshot step wrote:
//!   hooks_refusing_pre_commit_stops_save_with_its_output_and_leaves_branch_index_and_commits_but_keeps_its_snapshot;
//! - a refusing commit-msg does the same:
//!   hooks_refusing_commit_msg_stops_save_and_leaves_branch_index_and_commits_but_keeps_its_snapshot;
//! - a commit-msg rewrite of the subject is the commit's message:
//!   hooks_commit_msg_rewrite_of_the_subject_is_the_saved_commits_message;
//! - a commit-msg that drops the trailers still gets each once, and the next save reuses the change ID:
//!   hooks_commit_msg_that_drops_the_trailers_still_saves_each_once_and_the_next_save_reuses_the_id.
//!
//! Not yet covered by an integration test: IndexNotSet from an unchanged save, OpRepeated and ChangeId.

use crate::run_save_hooks::run_save_hooks;
use crate::save_through::save_through;
use crate::{SaveHooksError, SaveOutcome, SnapshotTarget};
use gitio::Git;
use std::path::Path;

/// Saves `folder`'s files as a commit on its branch: `sentence` is the subject, the parent is HEAD, and the
/// trailers are Mortar-Change-Id, Mortar-Request and Mortar-Zone. The change ID is HEAD's when HEAD's
/// Mortar-Request and Mortar-Zone are `target`'s, else a new one. The tree is snapshot's, with the same
/// built-in excludes, `extra_excludes` and `size_cap`; its refused list is passed through. `git` gives the binary
/// and environment; every run is in `folder`, which must be the folder's top.
///
/// The snapshot step is the first that writes, and moves the target's snapshot ref as snapshot does (when the
/// tree differs from the last snapshot), even when no commit is then written. A tree equal to HEAD's writes no
/// commit, runs no hook and leaves the branch untouched: written false, HEAD as found, change_id None, and the
/// folder's index set to HEAD's tree, so a save after IndexNotSet repairs the index. Otherwise the pre-commit and
/// commit-msg hooks run as `git commit` would, before the commit is written, on the saved tree and the built message;
/// the committed message is the one commit-msg leaves, with Mortar-Change-Id, Mortar-Request and Mortar-Zone added
/// again when the hook dropped or changed them. The branch then moves through one op log entry and the folder's index
/// is set to the saved tree. Either index step runs with every GIT_INDEX_FILE entry removed from `git`'s env, so it
/// sets the folder's own index. The folder's files are never touched.
///
/// Errors: HookRefused when a hook refuses: no save commit was written, no branch moved, no save op was logged and
/// the folder's index is as it was; a snapshot step that wrote keeps its snapshot ref and its op. Every other error
/// is Snapshot: BadSentence before anything is read or written; UnbornHead and DetachedHead before the snapshot runs;
/// snapshot's own errors; then, after the snapshot step, with no commit written and no branch moved: Trailers when
/// HEAD's trailers cannot be read, ChangeIdMissing when HEAD is this request's and zone's but has no change ID,
/// ChangeId when a new ID cannot be drawn; BranchMoved when the branch was not at the HEAD read, and OpRepeated when
/// the op key was already done (in both the commit was written and the branch did not move); IndexNotSet when the
/// index could not be set, after the branch moved (a written save) or with the branch at HEAD (an unchanged one);
/// Git when another git run fails, and Oplog when apply does. The caller holds the lock and runs oplog::recover.
pub fn save_with_hooks(
    git: &Git,
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    extra_excludes: &[String],
    size_cap: u64,
) -> Result<SaveOutcome, SaveHooksError> {
    save_through(git, folder, target, sentence, extra_excludes, size_cap, run_save_hooks).map(|saved| saved.outcome)
}

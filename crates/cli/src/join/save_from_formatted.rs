//! save_from_formatted: the one snapshot and save of a folder, with the formatter when one is given and the folder's
//! pre-commit and commit-msg hooks run on the save's commit, shared by ccwuji join and ccwuji save (save calls it only when a
//! formatter is configured).
//! No unit test: it runs git, the formatter and the hooks and appends to the op log, and its own decisions (HEAD with
//! no commit is UnbornHead; a hook's refusal is HookRefused; a refused path is PathsRefused; the flag of whether the formatter's snapshot moved the
//! ref) are covered by the integration tests in crates/cli/tests/save_join_runs, with the ccwuji binary as a child
//! process in a throwaway repository:
//! - a formatter that commits on the request branch, then join saves on that tip and fast-forwards the zone:
//!   joins.rs::join_saves_on_branch_moved_by_formatter_then_fast_forwards_zone;
//! - the same through save, the formatter's commit the save's parent:
//!   saves.rs::save_uses_request_branch_tip_moved_by_formatter_as_parent;
//! - a detached HEAD with a formatter keeps the edit in the snapshot, is refused naming the moved snapshot ref and
//!   moves no request branch:
//!   saves.rs::detached_head_save_with_formatter_preserves_edit_in_snapshot_without_moving_request_branch;
//! - HEAD with no commit is refused and moves no ref:
//!   joins.rs::unborn_head_join_is_refused_without_moving_any_refs;
//! - a refusing pre-commit or commit-msg hook, with and without a formatter, is exit 3 refused with the hook's output
//!   and moves no branch: saves.rs::save_hook_refusals_with_and_without_formatter;
//! - the same through join, which joins nothing and moves neither the request nor the zone:
//!   joins.rs::join_hook_refusals_leave_request_and_zone_unmoved;
//! - a changed path outside the request's paths refuses join's save, listing it, and moves neither the request nor
//!   the zone: save_rule_tests.rs::join_refuses_unsaved_outside_paths_without_moving_branches.

use std::path::Path;

use gitio::Git;
use snapshot::{
    save_from_snapshot, snapshot_folder_formatted, FormatterRun, SaveError, SaveRule, SavedWithSnapshot, SnapshotError,
    SnapshotTarget,
};

use crate::config::SnapshotSettings;

/// Runs `settings`' formatter (None runs none) with a snapshot (snapshot_folder_formatted, leaving out each folder
/// named in its excludes at any depth and each new file over its cap), reads HEAD through `git`, then saves from that
/// snapshot (save_from_snapshot, which takes no second one, checks the changed paths against `rule` and runs the
/// pre-commit and commit-msg hooks before it writes the commit) with `sentence`. HEAD is read after the formatter because the formatter may move the branch and
/// snapshot_folder_formatted builds its tree on HEAD as the formatter left it; the caller holds the lock, so nothing
/// runs between the snapshot and the read.
///
/// Answers the save, the formatter's run (None when nothing ran) and whether the snapshot moved the snapshot ref.
/// An error carries that same flag for the steps before it: false when the snapshot itself fails. A path the rule
/// refuses is PathsRefused and a hook's refusal HookRefused (no save commit written, no branch moved in either).
/// Every other error is Snapshot: the snapshot's and the save's
/// own errors, UnbornHead for HEAD with no commit, and Git for a git error reading HEAD.
pub(crate) fn save_from_formatted(
    git: &Git,
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    settings: &SnapshotSettings,
    rule: &SaveRule,
) -> Result<(SavedWithSnapshot, Option<FormatterRun>, bool), (SaveError, bool)> {
    let (excludes, cap, formatter) = (&settings.excludes, settings.cap_bytes, settings.formatter.as_ref());
    let mut taken = snapshot_folder_formatted(folder, target, excludes, cap, formatter)
        .map_err(|error| (SaveError::Snapshot(error), false))?;
    let written = taken.written;
    let formatted = taken.formatted.take();
    let (_, head) = git.head(folder).map_err(|error| (SaveError::Snapshot(SnapshotError::Git(error)), written))?;
    let Some(built_on) = head else {
        let unborn = SnapshotError::UnbornHead { folder: folder.to_path_buf() };
        return Err((SaveError::Snapshot(unborn), written));
    };
    let saved = save_from_snapshot(folder, target, sentence, &built_on, taken, rule)
        .map_err(|error| (error, written))?;
    Ok((saved, formatted, written))
}

//! snapshot_formatted: run the caller's formatter over a folder's changed files, then save the folder's files as a
//! commit on the target's snapshot ref, with the caller's excludes as git pathspecs.
//! No unit test: it only calls take_snapshot with Excludes::Pathspecs; take_snapshot's header lists the
//! integration cases, run through snapshot, and run_formatter's the formatter cases.

use crate::excludes::Excludes;
use crate::take_snapshot::take_snapshot;
use crate::{Formatter, SnapshotError, SnapshotOutcome, SnapshotTarget};
use gitio::Git;
use std::path::Path;

/// Runs `formatter` over `folder`'s changed files, then saves `folder`'s files, minus the built-in excludes,
/// `extra_excludes` (git pathspecs, passed as given) and each new file (not in HEAD) over `size_cap` bytes, listed
/// in refused, as a commit on the target's snapshot ref (snapshot_ref_name: `refs/mortar/snap/<zone>/<request>`, or
/// `refs/mortar/trysnap/<zone>/<request>/<k>` with attempt k (from 1)), with parents [HEAD] for the ref's
/// first snapshot and [HEAD, previous snapshot] after that. `_git` is not used: every run uses git from PATH in
/// `folder`, which must be the folder's top.
///
/// The formatter runs over run_formatter's files (the changed then untracked regular files the snapshot would save
/// differently from HEAD, not conflicted), so the snapshot saves the formatted files; the run is in `formatted`.
/// `formatter` is taken as the caller has it configured: None runs nothing, not even git status, and gives
/// formatted None (run_formatter returns first); no file to format gives formatted None too. A formatter that
/// fails, cannot start or runs past its timeout (killed and reaped) is listed in formatted and does not stop the
/// snapshot. The folder's index is untouched
/// (gitio's snapshot_tree builds the tree in a temp index); its files change only by what the formatter writes.
///
/// A tree equal to the last snapshot's writes nothing and returns that snapshot with written false; that is the
/// only written-false answer. Otherwise the ref moves through one op log entry and the answer is written true; a
/// ref not at the value read gives RefMoved, and an op key the log already holds as done gives OpRepeated; in both
/// nothing moved.
///
/// Callers wanting the default cap pass DEFAULT_SIZE_CAP. The caller runs oplog::recover and holds the lock around
/// this call, as every command does.
pub fn snapshot_formatted(
    _git: &Git,
    folder: &Path,
    target: &SnapshotTarget,
    extra_excludes: &[String],
    size_cap: u64,
    formatter: Option<&Formatter>,
) -> Result<SnapshotOutcome, SnapshotError> {
    take_snapshot(folder, target, Excludes::Pathspecs(extra_excludes), size_cap, formatter)
}

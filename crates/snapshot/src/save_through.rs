//! save_through: the body of save_with_hooks and save, with the excludes and the hook step as parameters. It reads
//! the sentence and HEAD (save_message, save_head), takes the snapshot (take_snapshot, with no formatter), and hands
//! the rest to save_snapshot_onto with HEAD as the commit the snapshot was built on and `hooks` passed on.
//! No unit test: it runs git and holds no decision of its own; save_with_hooks.rs and save.rs list its decisions and
//! the integration cases, which run through them.

use crate::excludes::Excludes;
use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use crate::take_snapshot::take_snapshot;
use crate::{SavedWithSnapshot, SnapshotError, SnapshotTarget};
use gitio::{Git, Oid};
use std::path::Path;

/// Saves `folder`'s files as save_with_hooks says, minus `excludes`, with `hooks` as save_snapshot_onto's hook step:
/// it runs on the written shape only and answers the commit it wrote of the snapshot's tree on HEAD. Errors are the
/// Snapshot errors save_with_hooks names, then `hooks`' own.
pub(crate) fn save_through<E: From<SnapshotError>>(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    excludes: Excludes,
    size_cap: u64,
    hooks: impl FnOnce(&Git, &Oid, &Oid, String, &[(String, String)]) -> Result<Oid, E>,
) -> Result<SavedWithSnapshot, E> {
    let git = Git::new(folder);
    let subject = save_message(sentence)?;
    let (branch, head) = save_head(folder, git.head(folder).map_err(SnapshotError::Git)?)?;
    let snap = take_snapshot(folder, target, excludes, size_cap, None)?;
    save_snapshot_onto(&git, target, &subject, (branch, head.clone()), head, snap, hooks)
}

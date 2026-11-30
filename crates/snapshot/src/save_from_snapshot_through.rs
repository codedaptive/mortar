//! save_from_snapshot_through: the body of save_from_snapshot_with_hooks and save_from_snapshot, with the hook step
//! as a parameter. It
//! reads the sentence and HEAD (save_message, save_head) and hands the passed snapshot to save_snapshot_onto with
//! `hooks` passed on.
//! No unit test: it runs git and holds no decision of its own; save_message, save_head and save_snapshot_onto's
//! decisions have their tests, and save_from_snapshot_with_hooks.rs and save_from_snapshot.rs list the integration
//! cases.

use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use crate::{SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget};
use gitio::{Git, Oid};
use std::path::Path;

/// Saves `folder`'s files from `snap` as save_from_snapshot_with_hooks says, with `hooks` as save_snapshot_onto's
/// hook step: it runs on the written shape only and answers the commit it wrote of `snap`'s tree on `built_on`.
/// Errors are the Snapshot errors save_from_snapshot_with_hooks names, then `hooks`' own.
pub(crate) fn save_from_snapshot_through<E: From<SnapshotError>>(
    folder: &Path,
    target: &SnapshotTarget,
    sentence: &str,
    built_on: &Oid,
    snap: SnapshotOutcome,
    hooks: impl FnOnce(&Git, &Oid, &Oid, String, &[(String, String)]) -> Result<Oid, E>,
) -> Result<SavedWithSnapshot, E> {
    let git = Git::new(folder);
    let subject = save_message(sentence)?;
    let head = save_head(folder, git.head(folder).map_err(SnapshotError::Git)?)?;
    save_snapshot_onto(&git, target, &subject, head, built_on.clone(), snap, hooks)
}

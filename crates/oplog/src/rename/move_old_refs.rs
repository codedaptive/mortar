//! The rename's move, step 3: the refs under the old prefixes, moved to the new ones as one op.
//! No unit test: it runs git, takes the `rename` lock and appends to the op log. renamed_ref_name_tests,
//! rename_ref_moves_tests and rename_refs_op_tests cover the plan. Covered by the crate's integration tests:
//! tests/oplog/rename_layout.rs (the refs move as one done op; none left: no lock and nothing written; the folder
//! not moved: refused with no store made), tests/oplog/rename_kill.rs (a kill before or after the transaction,
//! recovered, then a repeat moves once; a killed refs op settled failed by the next run, another kind left open)
//! and tests/oplog/rename_race.rs (two runs at once, one op done).

use std::path::Path;

use gitio::{Git, GitError, Oid};

use super::{
    rename_ref_moves, rename_refs_op, RenameError, NEW_STORE_FOLDER, OLD_BACKUP_REFS, OLD_REFS, OLD_STORE_FOLDER,
    RENAME_REFS_KIND,
};
use crate::apply::{apply, new_op_id, with_lock, ApplyOutcome, HeldLockError};
use crate::locks::{LockName, PidProbe};
use crate::recover::recover_kind;
use crate::store::{unix_now, OplogError};

/// No old refs: Ok(None), with no lock taken and nothing written. The old store folder there and the new one not:
/// FolderNotMoved, nothing created, because taking the lock would make the new store folder beside the old one.
/// Otherwise, under the `rename` lock, it first settles each open `rename-refs` intent as recover would (a kill part
/// way), leaving open intents of other kinds for their own lock holders, then lists the old refs again (a racing run
/// may have moved them: Ok(None)) and applies one `rename-refs` op by `actor`; apply's outcome comes back. An error
/// settling is RenameError::Oplog.
pub fn move_old_refs(
    git: &Git,
    common: &Path,
    actor: &str,
    pids: &dyn PidProbe,
) -> Result<Option<ApplyOutcome>, RenameError> {
    if list_old_refs(git).map_err(|e| RenameError::Oplog(OplogError::Git(e)))?.is_empty() {
        return Ok(None);
    }
    let old = common.join(OLD_STORE_FOLDER);
    if old.is_dir() && !common.join(NEW_STORE_FOLDER).exists() {
        return Err(RenameError::FolderNotMoved { old });
    }
    with_lock(git, common, &LockName::Rename, "rename-refs", pids, || {
        recover_kind(git, common, RENAME_REFS_KIND)?;
        let refs = list_old_refs(git).map_err(OplogError::Git)?;
        if refs.is_empty() {
            return Ok(None);
        }
        let op = rename_refs_op(rename_ref_moves(&refs)?, new_op_id(), unix_now(), actor);
        apply(git, common, &op).map(Some)
    })
    .map_err(|e| match e {
        HeldLockError::Lock(e) => RenameError::Lock(e),
        HeldLockError::Oplog(e) | HeldLockError::Work(e) => RenameError::Oplog(e),
    })
}

/// The refs under both old prefixes, the plain ones first.
fn list_old_refs(git: &Git) -> Result<Vec<(Oid, String)>, GitError> {
    let mut refs = git.list_refs(OLD_REFS)?;
    refs.extend(git.list_refs(OLD_BACKUP_REFS)?);
    Ok(refs)
}

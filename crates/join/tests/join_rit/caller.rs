//! Runs restore-RIT work as a join caller: under the zone's join lock, after oplog recovery.

use super::restore_support::{ACTOR, ZONE};
use gitio::Git;
use join::JoinRunError;
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};

pub(super) fn caller<T>(git: &Git, folder: &std::path::Path, work: impl FnOnce() -> Result<T, JoinRunError>)
    -> Result<T, JoinRunError>
{
    let common = git.common_dir().unwrap();
    assert_eq!(git.git_dir(folder).unwrap(), common);
    match with_lock(git, &common, &LockName::Join(ZONE.into()), ACTOR, &KillPidProbe, || {
        oplog::recover(git, &common).map_err(JoinRunError::Oplog)?; work()
    }) {
        Ok(value) => Ok(value), Err(HeldLockError::Work(error)) => Err(error), Err(other) => panic!("caller lock: {other:?}"),
    }
}

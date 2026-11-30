use super::Prepared;
use oplog::{KillPidProbe, LockName};
use std::fmt::Debug;

pub fn with_lock<T, E: Debug>(p: &Prepared, work: impl FnOnce() -> Result<T, E>) -> T {
    oplog::with_lock(&p.f.git, &p.f.common, &LockName::Land, "rit3-lock", &KillPidProbe, work).unwrap()
}

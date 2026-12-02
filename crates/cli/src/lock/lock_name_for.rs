//! The oplog lock a verb takes before it moves a ref.
//! Shell API: `ccwuji join` and `ccwuji resolve` (through request_run_for), `ccwuji save` and `ccwuji undo` (through
//! save_run_for), `ccwuji need` (run_need) and `ccwuji snapshot` (run_snapshot) call it; the other verbs that move a
//! ref name their lock themselves.

use oplog::LockName;

use crate::args::LockNeed;

/// Join is `zone`'s join lock, Land the landing lock, Folders the folders lock; NoLock takes none (None), and so do
/// FromRefs, whose verb chooses its lock from the refs it names (restore_lock), and FromFolder, whose verb
/// (`ccwuji commit-files`) chooses land or join-<zone> from the folder it runs in.
pub fn lock_name_for(need: LockNeed, zone: &str) -> Option<LockName> {
    match need {
        LockNeed::NoLock => None,
        LockNeed::Join => Some(LockName::Join(zone.to_string())),
        LockNeed::Land => Some(LockName::Land),
        LockNeed::Folders => Some(LockName::Folders),
        LockNeed::FromRefs | LockNeed::FromFolder => None,
    }
}

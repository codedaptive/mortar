//! Runs a verb's act under its oplog lock, after recover.
//! Shell API: `ccwuji folder` (run_folder's runners), `ccwuji join` (run_join), `ccwuji need` (run_need),
//! `ccwuji resolve` (run_resolve), `ccwuji restore` (run_restore), `ccwuji save` (run_save), `ccwuji guard`
//! (run_guard_install, run_guard_status), `ccwuji squash` (run_squash), `ccwuji withdraw` (run_withdraw),
//! `ccwuji rereview` (run_rereview), `ccwuji commit-files` (run_commit_files_zone, run_commit_files_integration),
//! `ccwuji back-out` (run_back_out), `ccwuji publish` (run_publish), `ccwuji would-merge` (run_would_merge),
//! `ccwuji bisect` (run_bisect), `ccwuji backup` (run_backup), `ccwuji restore-backup` (run_restore_backup),
//! `ccwuji land` (run_land), `ccwuji after-publish` (run_after_publish), `ccwuji snapshot` (run_snapshot),
//! `ccwuji sweep` (run_sweep) and `ccwuji undo` (run_undo) call it, and so will each later verb that moves a ref.
//! No unit test: it takes a real lock file and runs git and the op log; lock_report_tests and
//! failure_report_tests cover what it reports. The integration tests
//! crates/cli/tests/save_join_runs/{recovery,joins}.rs cover, with the ccwuji binary as a
//! child process in a throwaway repository and `ccwuji join`: a lock held by a live pid is exit 4 naming the holder's
//! pid, host and since, and the act does not run; an open intent left in the op log is settled by recover before
//! the act runs; the lock file is gone after the act, whether it was done or refused; an act's refusal comes back
//! as its own report.

use std::path::Path;

use gitio::Git;
use oplog::{recover, with_lock, HeldLockError, LockName, PidProbe};

use super::lock_report;
use crate::report::{failure_report, Report};

/// Holds `name` under `common`, recording `key` as the lock holder's op key (not passed to the op log's apply),
/// runs oplog recover, then `act`. A lock refusal is lock_report; recover or the op log
/// failing is failure_report; `act`'s own report comes back as it is.
pub fn locked_act<T>(
    git: &Git,
    common: &Path,
    name: &LockName,
    key: &str,
    pids: &dyn PidProbe,
    verb: &str,
    act: impl FnOnce() -> Result<T, Report>,
) -> Result<T, Report> {
    with_lock(git, common, name, key, pids, || {
        recover(git, common).map_err(|error| failure_report(verb, &error.to_string()))?;
        act()
    })
    .map_err(|error| match error {
        HeldLockError::Lock(error) => lock_report(verb, &error),
        HeldLockError::Oplog(error) => failure_report(verb, &error.to_string()),
        HeldLockError::Work(report) => report,
    })
}

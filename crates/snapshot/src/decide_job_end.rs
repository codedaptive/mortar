//! decide_job_end: whether this poll ends the formatter's job object (Windows). Pure, so it is compiled on every
//! platform and decide_job_end_tests runs it on the Mac too.

use crate::formatter_wait::FormatterWait;
use crate::leader_state::LeaderState;

/// True when the job has not been ended yet and either the leader is no longer running (seen exited, reaped or not:
/// the processes it started are ended before the snapshot is taken, as decide_group_kill does for an unreaped leader
/// on Linux and macOS), or the leader is still running at the limit (`step` Kill). Unlike a process group, the job is
/// ended through its own handle, not by an id, so a reaped leader is no bar: there is no id another process could have
/// taken.
// Compiled on every platform, called only by run_formatter_child's Windows arm: elsewhere it has no caller.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn decide_job_end(leader: LeaderState, job_ended: bool, step: FormatterWait) -> bool {
    if job_ended {
        return false;
    }
    match leader {
        LeaderState::ExitedUnreaped | LeaderState::Reaped => true,
        LeaderState::Running => step == FormatterWait::Kill,
    }
}

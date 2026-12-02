//! Job::terminate: end every process in the job at once (Windows).
//! `unsafe` here: std cannot end a job object; the one windows-sys call is commented with its SAFETY reason.
//! No unit test: it is one extern call that ends real processes; the choice of when is decide_job_end's, which has
//! its test. Proved on Windows by
//! tests/snapshot/formatter_job.rs::formatter_timeout_ends_its_child_in_the_job, through run_in_group.

use crate::job::Job;
use windows_sys::Win32::System::JobObjects::TerminateJobObject;

/// The exit code each process the job ends gets. Nothing reads it: a timed-out command's end is TimedOut, and the
/// processes it started have no result of their own.
const ENDED_CODE: u32 = 1;

impl Job {
    /// Ends every process in the job, the command and all it started. Windows has no gentler signal to send first, so
    /// the end is immediate. The result is dropped: the job may already be empty.
    pub(crate) fn terminate(&self) {
        // SAFETY: `self.0` is the open job handle; the call takes it and an exit code and touches no memory of ours.
        unsafe { TerminateJobObject(self.0, ENDED_CODE) };
    }
}

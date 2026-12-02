//! Drop for Job: close the job's handle, which ends what is still in the job (Windows).
//! `unsafe` here: the one windows-sys call is commented with its SAFETY reason.
//! No unit test: it is one extern call that closes a real job object, with no choice of its own.
//! Every Windows run_formatter_child call that starts its job drops it at return, so
//! tests/snapshot/formatter_job.rs::formatter_timeout_ends_its_child_in_the_job exercises it; that test's job is also
//! terminated before the drop, so it does not isolate the close.

use crate::job::Job;
use windows_sys::Win32::Foundation::CloseHandle;

impl Drop for Job {
    /// Closes the job's handle. The job is made with kill-on-close and this is its only handle, so closing it also ends
    /// every process still in it, also when run_formatter_child returns early on an error.
    fn drop(&mut self) {
        // SAFETY: `self.0` is the job handle Job::start opened; this Job owns it alone and it is not used after this
        // call. A failed close leaves nothing to do, so its result is dropped.
        unsafe { CloseHandle(self.0) };
    }
}

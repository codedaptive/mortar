//! Job: the job object one run_formatter_child command and every process it starts belong to (Windows).
//! No unit test: it is only a handle, with no choice of its own; when the job is ended is decide_job_end's, which has
//! its test, and its methods' files say how each is proved.

use windows_sys::Win32::Foundation::HANDLE;

/// The open handle of the job object that holds one timed command and, since a process a job member starts joins the
/// job too, its whole tree. Made by Job::start, which sets kill-on-close; this is the job's only handle, so dropping
/// it ends whatever is still in the job.
pub(crate) struct Job(pub(super) HANDLE);

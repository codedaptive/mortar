//! Job::start: spawn a command suspended, put it in a new kill-on-close job object, then let it run (Windows).
//! `unsafe` here: std cannot make a job object; the windows-sys calls are each commented with their SAFETY reason.
//! No unit test: it makes a real job object and resumes a real process; the choice of when the job is ended is
//! decide_job_end's, which has its test. The success path is proved on Windows by
//! tests/snapshot/formatter_job.rs::formatter_timeout_ends_its_child_in_the_job, through run_in_group; the cleanup
//! after a failed job step (create, set info, assign or resume) is not tested.

use crate::job::Job;
use crate::resume_threads::resume_threads;
use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::ptr;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

impl Job {
    /// Spawns `command` suspended, makes a new unnamed job object with kill-on-close set, puts the child in it, then
    /// resumes the child's threads. Suspended, the child joins the job before it can start a process of its own, so
    /// every process it starts joins the job too. A spawn error is the Err as it is. When a later step fails (job
    /// create, set info, assign or resume), the suspended child is killed and reaped, then that step's error is the
    /// Err: nothing is left suspended for ever.
    pub(crate) fn start(command: &mut Command) -> io::Result<(Child, Job)> {
        command.creation_flags(CREATE_SUSPENDED);
        let mut child = command.spawn()?;
        match job_for(&child) {
            Ok(job) => Ok((child, job)),
            Err(error) => {
                // Errors dropped: the child may already be ended by the job's close, and the step's error is the
                // one to report.
                let _ = child.kill();
                let _ = child.wait();
                Err(error)
            }
        }
    }
}

/// The new job holding `child`, resumed. Each failed job call is io::Error::last_os_error(), and resume_threads's
/// error is returned as it is; a job made before the failure is closed as it drops here.
fn job_for(child: &Child) -> io::Result<Job> {
    // SAFETY: both arguments may be null (default security, no name); the handle returned, if any, is owned by the
    // Job made from it at once.
    let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = Job(handle);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `job.0` is the open job handle; the pointer and length describe `limits`, a live value of the structure
    // this information class reads, and the call only reads it.
    let set = unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast::<c_void>(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if set == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `job.0` is the open job handle and the process handle is `child`'s own, open while `child` lives, which
    // it does for the whole call.
    if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    resume_threads(child.id())?;
    Ok(job)
}

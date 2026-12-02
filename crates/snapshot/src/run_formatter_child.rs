//! run_formatter_child: run one child (on Unix as the leader of its own process group, on Windows in a job object of
//! its own), read its stderr, and kill the group or end the job, and the child if it is still running, at its end or
//! its limit. Its one caller is run_in_group.
//! No unit test: it is process I/O, and decide_formatter_wait, decide_group_kill, decide_job_end and
//! decide_formatter_end, which decide each poll, have their tests; kill_process_group and the job files hold the
//! system calls.
//! On Unix the child leads a new group whose id is its pid. The group is signalled only while the child is
//! unreaped, since a reaped leader's group id may be reused. At its limit a running child's group is
//! killed, then the child is killed and reaped, and the call returns without waiting for the stderr read
//! (TimedOut). On Linux and macOS a normal exit is seen with WNOWAIT, the group is killed, then the child is
//! reaped: no process it started is left to write into the snapshot, and none holding stderr holds the call. On other
//! Unix there is no peek: after a normal exit (seen by try_wait, which reaps) the group is not signalled, so processes
//! it started are left, and one holding stderr holds the call until the limit (then Exited with the child's own
//! exit, the pipe held). A process that leaves the group (setsid, setpgid) is out of reach of a group kill; the
//! limit still bounds the call.
//! On Windows there is no process group: Job::start spawns the child suspended and puts it in a new kill-on-close job
//! before it runs, so every process it starts joins the job. try_wait sees the child's exit and reaps it; once the
//! child is seen exited, or is still running at its limit, the whole job is ended (TerminateJobObject on the job's
//! handle, so a reaped child is no bar), then a running child is killed and reaped. Nothing it started outlives the
//! call: the job's handle closes at return, also on an error, and kill-on-close ends what is left.
//! A stderr read error or a panicked reader is the Err only where the reader is joined (exited, stderr at EOF); where
//! it is left detached (TimedOut, or a held pipe at the limit) the read error is dropped.
//! The integration cases that reach it are run_in_group's header's.

use crate::child_exit::ChildExit;
use crate::decide_formatter_end::decide_formatter_end;
use crate::decide_formatter_wait::decide_formatter_wait;
// A process group and its signal are Unix's; Windows bounds the child with a job object instead.
#[cfg(unix)]
use crate::{decide_group_kill::decide_group_kill, kill_process_group::kill_process_group};
// The job object is a Windows-only kernel object; Unix bounds the child with a process group instead.
#[cfg(windows)]
use crate::{decide_job_end::decide_job_end, job::Job};
use crate::formatter_end::FormatterEnd;
use crate::kept_bytes::kept_bytes;
use crate::kill_process_group::peek_leader_exit;
use crate::leader_state::LeaderState;
use crate::read_capped::read_capped;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// How long the loop sleeps between polls. It bounds how late past the limit the kill comes; at 10 ms the polling
/// costs little CPU.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Runs `program` with `argv` in `folder`, stdin and stdout null. Gives Exited with its exit code (None when killed
/// by a signal) and the first FORMATTER_STDERR_CAP bytes of its stderr when it exits and its stderr reaches EOF; or,
/// when it has exited but its stderr is still open `limit` after its spawn, Exited with its exit code and the stderr
/// read so far; or, when it is still running `limit` after its spawn, TimedOut with `limit` and the stderr read so
/// far, after its group (on Windows its job) and it are killed and it is reaped. A thread drains stderr meanwhile, so
/// the child never blocks writing to a full pipe. An error from spawning (on Windows also from starting its job),
/// polling or reaping is the Err, as is a stderr read error (or a panicked reader) on the exited-and-EOF path. The
/// child is reaped before a polling error returns.
pub(crate) fn run_formatter_child(
    program: &Path,
    argv: &[OsString],
    folder: &Path,
    limit: Duration,
) -> io::Result<ChildExit> {
    let mut command = Command::new(program);
    command.args(argv).current_dir(folder).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    // A process group is Unix's; Windows has none and puts the child in a job object (Job::start) instead.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    // Without Windows' job object, a plain spawn.
    #[cfg(not(windows))]
    let mut child = command.spawn()?;
    // The pid names the process group to signal, which only Unix has.
    #[cfg(unix)]
    let pid = child.id();
    // The job object is a Windows-only kernel object.
    #[cfg(windows)]
    let (mut child, job) = Job::start(&mut command)?;
    let start = Instant::now();
    let kept = Arc::new(Mutex::new(Vec::new()));
    let pipe = child.stderr.take();
    let reader = {
        let kept = Arc::clone(&kept);
        thread::spawn(move || pipe.map_or(Ok(()), |pipe| read_capped(pipe, &kept)))
    };
    let mut status = None;
    let mut group_killed = false;
    loop {
        let leader = observe_leader(&mut child, &mut status).inspect_err(|_| {
            // No group signal: a failed wait (such as ECHILD) is no proof the leader is unreaped.
            let _ = child.kill();
            let _ = child.wait();
        })?;
        let step = decide_formatter_wait(start.elapsed(), limit, leader == LeaderState::Reaped && reader.is_finished());
        // Signalling a process group is Unix's.
        #[cfg(unix)]
        if decide_group_kill(leader, group_killed, step) {
            // Errors dropped: a group already gone (ESRCH) is Ok already, any other (such as EPERM) cannot be acted
            // on, and at the limit the child itself is still killed below.
            let _ = kill_process_group(pid);
            group_killed = true;
        }
        // Ending a job object is Windows'; `group_killed` then means the job has been ended.
        #[cfg(windows)]
        if decide_job_end(leader, group_killed, step) {
            job.terminate();
            group_killed = true;
        }
        if leader == LeaderState::ExitedUnreaped {
            status = Some(child.wait()?);
        }
        match (decide_formatter_end(step, status.is_some()), status) {
            (None, _) => thread::sleep(POLL_INTERVAL),
            (Some(FormatterEnd::Exited), Some(exit)) => {
                reader.join().map_err(|_| io::Error::other("the formatter's stderr reader panicked"))??;
                return Ok(ChildExit::Exited { code: exit.code(), stderr: kept_bytes(&kept) });
            }
            (Some(FormatterEnd::ExitedPipeHeld), Some(exit)) => {
                return Ok(ChildExit::Exited { code: exit.code(), stderr: kept_bytes(&kept) });
            }
            // TimedOut: the one end reached with the child unreaped. It may already be dead from the group kill (the
            // job's end on Windows); a failed kill then changes nothing, and wait reaps it.
            (Some(_), _) => {
                let _ = child.kill();
                child.wait()?;
                return Ok(ChildExit::TimedOut { limit, stderr: kept_bytes(&kept) });
            }
        }
    }
}

/// Where the child is, with `status` holding its exit once reaped. On Linux and macOS its exit is seen without
/// reaping it (peek_leader_exit); elsewhere try_wait sees it and reaps it.
fn observe_leader(child: &mut Child, status: &mut Option<ExitStatus>) -> io::Result<LeaderState> {
    if status.is_some() {
        return Ok(LeaderState::Reaped);
    }
    match peek_leader_exit(child.id())? {
        Some(true) => Ok(LeaderState::ExitedUnreaped),
        Some(false) => Ok(LeaderState::Running),
        None => {
            *status = child.try_wait()?;
            Ok(if status.is_some() { LeaderState::Reaped } else { LeaderState::Running })
        }
    }
}

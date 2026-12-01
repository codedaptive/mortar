//! The OS answer to "is this process alive?": on Unix it runs `kill -0 <pid>` and kill_status_alive reads the
//! result; on Windows it runs `tasklist /FI "PID eq <pid>" /FO CSV /NH` and tasklist_pid_alive reads the rows.
//! No unit test: it runs a real program against a real process. The crate's integration tests (tests/oplog/locks.rs)
//! cover the Unix probe on macOS: a live pid (this process) is alive and a dead pid is not. The Windows probe is
//! proven by the Windows run; its CSV reading by tasklist_pid_alive's unit test.

use std::process::Command;

use super::PidProbe;
#[cfg(unix)]
use super::kill_status_alive;
#[cfg(not(unix))]
use super::tasklist_pid_alive;

/// The pid probe that asks the OS.
pub struct KillPidProbe;

impl PidProbe for KillPidProbe {
    /// Asks `kill -0` on Unix and `tasklist` on Windows, each run by bare name through PATH. When the probe
    /// cannot be run, answers alive: a lock is never taken over on doubt.
    fn pid_alive(&self, pid: u32) -> bool {
        #[cfg(unix)]
        let probe = Command::new("kill").arg("-0").arg(pid.to_string()).output();
        #[cfg(not(unix))]
        let probe = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).output();
        match probe {
            #[cfg(unix)]
            Ok(out) => kill_status_alive(out.status.success(), &String::from_utf8_lossy(&out.stderr)),
            #[cfg(not(unix))]
            Ok(out) => tasklist_pid_alive(out.status.success(), &out.stdout, pid),
            Err(_) => true,
        }
    }
}

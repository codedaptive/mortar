//! A Ran from a finished child. Real processes: the shell step (steps/shell.rs) reads every git and `ccwuji` child
//! through it on every drive.

use std::process::Output;

use super::Ran;

impl Ran {
    pub fn from_output(output: Output) -> Ran {
        // A signal: only Unix ends a process by signal; on Windows a process ends with an exit code alone.
        #[cfg(unix)]
        let signal = std::os::unix::process::ExitStatusExt::signal(&output.status);
        // A signal: Windows has none, so no child there ends by one.
        #[cfg(not(unix))]
        let signal = None;
        Ran {
            code: output.status.code(),
            signal,
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}

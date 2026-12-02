//! ChildExit: how a run_in_group child ended, as run_formatter_child saw it. A declaration only;
//! decide_group_run_end_tests exercises it.

use std::time::Duration;

/// The raw end of one child, made by run_formatter_child and read by decide_group_run_end.
#[derive(Debug)]
pub(crate) enum ChildExit {
    /// The child exited by itself: `code` is its exit code, None when killed by a signal; `stderr` is what was read
    /// of its stderr, up to FORMATTER_STDERR_CAP bytes: all of it, unless another process still held the pipe open
    /// at the limit (on Linux and macOS only one outside the child's process group can, on Windows only one the child
    /// did not start).
    Exited { code: Option<i32>, stderr: Vec<u8> },
    /// The child was still running at `limit`, so its process group (Unix) or job object (Windows) was killed and it
    /// was reaped; `stderr` is what was read before the kill.
    TimedOut { limit: Duration, stderr: Vec<u8> },
}

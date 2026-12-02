//! FormatterEnd: how run_formatter_child ends a formatter run. A declaration only; decide_formatter_end_tests
//! exercises it.

/// The end decide_formatter_end gives run_formatter_child once a poll's step is no longer Wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FormatterEnd {
    /// The leader is reaped and its stderr at EOF: join the reader and list its exit.
    Exited,
    /// The leader is reaped and its stderr is still open at the limit. Only a process outside its group (one that
    /// called setsid or setpgid) can still hold the pipe, since the group is gone on Linux and macOS; on Windows only
    /// one the leader did not start, since its job was ended. Leave the reader detached and list the leader's own
    /// exit with the stderr read so far.
    ExitedPipeHeld,
    /// The leader is still running at the limit; its group (Unix) or job (Windows) was ended this poll. Kill the
    /// leader too, reap it and list TimedOut.
    TimedOut,
}

//! GitError::is_unavailable: the typed check for a git that could not be run.

use crate::unavailable_stderr::UNAVAILABLE_STDERR;
use crate::GitError;

impl GitError {
    /// True for the GitError that From<VcsError> makes from VcsError::Unavailable (git could not be run) or
    /// VcsError::Stopped (stopped before it answered); false for any error with args or an exit code, and for any
    /// other refusal text.
    /// It answers without the caller matching stderr text.
    pub fn is_unavailable(&self) -> bool {
        self.args.is_empty() && self.code.is_none() && self.stderr == UNAVAILABLE_STDERR
    }
}

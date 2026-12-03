//! From<VcsError> for GitError: a ccvcslib error as the GitError a converted operation returns.

use crate::unavailable_stderr::UNAVAILABLE_STDERR;
use crate::GitError;
use ccvcslib::VcsError;

impl From<VcsError> for GitError {
    /// No args in every case. Failed keeps its message as stderr and git's exit status as code. NotAWorkingCopy is
    /// code 128 with stderr "fatal: not a git repository": ccvcslib gives it only for git's exit 128 saying so, and
    /// callers read a code as "git ran and found no repository". Unavailable, and Stopped (a git stopped before it
    /// answered), have no code and the fixed stderr UNAVAILABLE_STDERR, which GitError::is_unavailable checks for;
    /// Stopped's lock files are not carried.
    fn from(error: VcsError) -> GitError {
        match error {
            VcsError::Failed(failure) => GitError {
                args: Vec::new(),
                code: failure.exit_status,
                stderr: failure.message,
            },
            VcsError::NotAWorkingCopy => GitError {
                args: Vec::new(),
                code: Some(128),
                stderr: "fatal: not a git repository".to_string(),
            },
            VcsError::Unavailable | VcsError::Stopped { .. } => GitError::refusal(Vec::new(), UNAVAILABLE_STDERR),
        }
    }
}

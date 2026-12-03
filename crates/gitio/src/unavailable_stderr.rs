//! UNAVAILABLE_STDERR: the stderr of gitio's Unavailable refusal. A declaration only; git_error_is_unavailable_tests
//! and git_error_from_vcs_error_tests exercise it.

/// The stderr GitError::from gives ccvcslib's VcsError::Unavailable and VcsError::Stopped; is_unavailable compares
/// against it, so both read this one constant.
pub(crate) const UNAVAILABLE_STDERR: &str = "git could not be run";

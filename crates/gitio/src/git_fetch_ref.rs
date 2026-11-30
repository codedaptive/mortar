//! Git::fetch_ref: copy one remote ref onto one local ref. It asks ccvcslib's question 68 (`fetch_ref`) in the
//! repository and converts the answer; fetch_ref_outcome_from_fetch_tests covers the conversion.

use crate::fetch_ref_outcome_from_fetch::fetch_ref_outcome_from_fetch;
use crate::{FetchRefOutcome, Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// Sets local ref `dst` to the remote's ref `src`, forced even when that is not a fast-forward, writing no other
    /// ref: no tags, no FETCH_HEAD, no remote-tracking ref. MissingSource when the remote has no `src`, leaving `dst`
    /// untouched. Refused before git runs: an empty or option-like remote, and a `src` or `dst` not under `refs/` or
    /// holding `:`, `*`, `^`, a NUL or a line break. Any other failure is git's error with its exit code.
    pub fn fetch_ref(&self, remote: &str, src: &str, dst: &str) -> Result<FetchRefOutcome, GitError> {
        Ok(fetch_ref_outcome_from_fetch(GitVcs::default().fetch_ref(&self.repo, remote, src, dst)?))
    }
}

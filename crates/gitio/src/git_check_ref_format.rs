//! Git::check_ref_format: whether a full ref name is well formed. It asks ccvcslib's question 33
//! (`is_valid_ref_name`) in the repository; the answer needs no conversion. oplog's tests/oplog/ref_names.rs
//! (apply_refuses_a_name_git_check_ref_format_rejects_before_writing_an_intent) covers it: apply refuses a name git
//! rejects, as BadMove, before writing an intent.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// True when `refname` is a well-formed full ref name. False when git says it is not, and, without running git,
    /// for a name not starting with `refs/` or holding a NUL.
    pub fn check_ref_format(&self, refname: &str) -> Result<bool, GitError> {
        Ok(GitVcs::default().is_valid_ref_name(&self.repo, refname)?)
    }
}

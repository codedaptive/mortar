//! Git::list_refs: the refs under a prefix with their ids. It asks ccvcslib's question 32 (`refs_under`) in the
//! repository and converts the answer with ref_list_from_values.

use crate::ref_list_from_values::ref_list_from_values;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// Each ref whose full name starts with `prefix` (every ref when it is empty) as (id, full refname), in git's
    /// order; an annotated tag's id is the tag's own, unpeeled. A non-empty prefix not starting with `refs/` is an
    /// error with no code, before git runs.
    pub fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        ref_list_from_values(GitVcs::default().refs_under(&self.repo, prefix)?)
    }
}

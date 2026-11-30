//! Git::is_ancestor: whether one commit is an ancestor of another. It asks ccvcslib's question 43 (`is_ancestor`) in
//! the repository; the answer needs no conversion. No gitio test calls it.

use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// True when `a` is reachable from `b` through any parents, including `a == b`; false when it is not. An unknown
    /// commit is git's own error (exit 128), never false.
    pub fn is_ancestor(&self, a: &Oid, b: &Oid) -> Result<bool, GitError> {
        Ok(GitVcs::default().is_ancestor(
            &self.repo,
            &Revision(a.as_str().to_string()),
            &Revision(b.as_str().to_string()),
        )?)
    }
}

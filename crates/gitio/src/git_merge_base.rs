//! Git::merge_base: the best common ancestor of two commits. It asks ccvcslib's question 42 (`merge_base`) in the
//! repository and converts the revision to an Oid. land's tests/squash_zit/squash_cases.rs
//! (a_squash_keeps_origins_newer_change_and_adds_only_the_zones) reaches it through squash, which takes its base
//! from it.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// The best common ancestor of `a` and `b`, or None when their histories share no commit. An unknown commit is
    /// git's own error (exit 128).
    pub fn merge_base(&self, a: &Oid, b: &Oid) -> Result<Option<Oid>, GitError> {
        GitVcs::default()
            .merge_base(&self.repo, &Revision(a.as_str().to_string()), &Revision(b.as_str().to_string()))?
            .map(oid_from_revision)
            .transpose()
    }
}

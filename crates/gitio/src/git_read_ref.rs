//! Git::read_ref: one full ref's id. It asks ccvcslib's question 31 (`ref_value`) in the repository and converts the
//! revision to an Oid.
//! A corrupt (unreadable) ref reads as absent (None): git answers it with the same not-a-valid-ref line as an absent
//! one, so the two cannot be told apart from its output.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The id the full ref `refname` points at (a symbolic ref's target's id), or None when it is absent. A name not
    /// starting with `refs/` is an error with no code, before git runs.
    pub fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        GitVcs::default().ref_value(&self.repo, refname)?.map(oid_from_revision).transpose()
    }
}

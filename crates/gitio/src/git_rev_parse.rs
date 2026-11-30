//! Git::rev_parse: resolve a rev to a commit id. It asks ccvcslib's question 1 (`resolve_revision`) in the repository
//! and converts the revision to an Oid; a rev starting with `-` is None without running git.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The commit `rev` names (an annotated tag peeled to its commit), or None when it names no commit.
    pub fn rev_parse(&self, rev: &str) -> Result<Option<Oid>, GitError> {
        GitVcs::default().resolve_revision(&self.repo, rev)?.map(oid_from_revision).transpose()
    }
}

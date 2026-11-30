//! Git::first_parent_list: a tip's first-parent line back to a base, oldest first. It asks ccvcslib's question 41
//! (`first_parent_line`) in the repository and converts each revision to an Oid. No gitio test calls it.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// The commits on `tip`'s first-parent line that `base` cannot reach, oldest first; a merge's other parents and
    /// what only they reach are left out. Empty when `base` is `tip` or holds it. When `base` is not an ancestor of
    /// `tip` this is still an answer, not a refusal: the part of `tip`'s line that `base` cannot reach. An unknown
    /// commit is git's own error (exit 128).
    pub fn first_parent_list(&self, base: &Oid, tip: &Oid) -> Result<Vec<Oid>, GitError> {
        GitVcs::default()
            .first_parent_line(&self.repo, &Revision(base.as_str().to_string()), &Revision(tip.as_str().to_string()))?
            .into_iter()
            .map(oid_from_revision)
            .collect()
    }
}

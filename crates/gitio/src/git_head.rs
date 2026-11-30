//! Git::head: the branch a folder's HEAD names and the commit it points at. It asks ccvcslib's question 35
//! (`checked_out`) in `folder` and converts the revision to an Oid. Both answers come from one git run, so they stood
//! together. No gitio test calls it; crates/snapshot/tests/snapshot/save_cases.rs reaches it through save on a
//! detached and an unborn HEAD.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

impl Git {
    /// The full ref `folder`'s HEAD names (None when detached) and the commit it points at (None when unborn). A HEAD
    /// naming a ref outside `refs/heads/` is an error with no code.
    pub fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        let checked_out = GitVcs::default().checked_out(folder)?;
        Ok((checked_out.branch, checked_out.revision.map(oid_from_revision).transpose()?))
    }
}

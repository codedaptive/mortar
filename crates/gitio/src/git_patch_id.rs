//! Git::patch_id: the stable patch ID of one commit's change. It asks ccvcslib's question 44 (`change_identity`) in
//! the repository, which fixes the diff flags, config and environment, and reads the id with PatchId::parse. No gitio
//! test calls it.

use crate::{Git, GitError, Oid, PatchId};
use ccvcslib::{GitVcs, Revision, Vcs};

impl Git {
    /// The stable patch ID of `commit`'s change against its first parent: a root commit against the empty tree, a
    /// merge against its first parent. None when that change is empty. The same change on any parent gives the same
    /// ID; the message, author and dates never change it. A git failure, such as an unknown commit, is an error,
    /// never None.
    pub fn patch_id(&self, commit: &Oid) -> Result<Option<PatchId>, GitError> {
        GitVcs::default()
            .change_identity(&self.repo, &Revision(commit.as_str().to_string()))?
            .as_deref()
            .map(PatchId::parse)
            .transpose()
    }
}

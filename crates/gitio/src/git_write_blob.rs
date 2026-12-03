//! Git::write_blob: store bytes as a blob. It asks ccvcslib's question 76 (`write_blob`) in the repository and
//! answers its id. It only asks git, so it has no unit tests; its integration test (tests/typed/write_blob.rs)
//! reaches it.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The id of a blob holding `bytes` exactly as given, with no filter, attribute or line-ending conversion; empty
    /// bytes are the empty blob. Writes the object only: no ref moves, and the folder's index and files are untouched.
    pub fn write_blob(&self, bytes: &[u8]) -> Result<Oid, GitError> {
        oid_from_revision(GitVcs::default().write_blob(&self.repo, bytes)?)
    }
}

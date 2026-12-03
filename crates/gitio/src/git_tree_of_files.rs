//! Git::tree_of_files: write a tree of plain files. It asks ccvcslib's question 77 (`tree_of_entries`) in the
//! repository, each pair as q77's `File` kind, and answers the tree's id. It only asks git, so it has no unit tests;
//! its integration test (tests/typed/tree_of_files.rs) reaches it.

use crate::oid_from_revision::oid_from_revision;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, RevisionEntryKind, TreeEntryAt, Vcs};

impl Git {
    /// The id of the tree holding exactly `files`, each a plain file (mode 100644) at its path with its blob, folders
    /// made from the paths' parts; no files is the empty tree. A path q77 refuses (empty, a NUL, a leading or trailing
    /// `/`, an empty, `.` or `..` part, given twice, or also another file's folder) is a GitError naming it, with no
    /// exit code, before git runs; a blob the store lacks is a GitError with git's message and exit code. Writes
    /// objects only, on a temporary index: no ref moves, and the folder's own index and files are untouched.
    pub fn tree_of_files(&self, files: &[(String, Oid)]) -> Result<Oid, GitError> {
        let entry = |(path, blob): &(String, Oid)| TreeEntryAt {
            path: path.clone(),
            kind: RevisionEntryKind::File,
            id: Revision(blob.as_str().to_string()),
        };
        oid_from_revision(GitVcs::default().tree_of_entries(&self.repo, &files.iter().map(entry).collect::<Vec<_>>())?)
    }
}

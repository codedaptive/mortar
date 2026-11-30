//! Git::tree_entry_typed: the blob a path names in a tree, with a typed refusal. It asks ccvcslib's question 46
//! (`tree_entry`) in the repository with the path as given, and converts the entry with tree_entry_blob
//! (tree_entry_blob_tests.rs).

use crate::tree_entry_blob::tree_entry_blob;
use crate::{Git, GitError, Oid, TreeEntryError};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;

impl Git {
    /// The id of the blob (a file or a symlink) at `path`, taken from the root of `tree` (a tree or commit id), or
    /// None when the tree has no such path. The path is asked as its bytes on macOS and Linux, so a name that is not
    /// UTF-8 or starts with `-` is found as stored. A path naming a folder or a submodule is refused as NotABlob,
    /// carrying the path and the kind; every other refusal is Git, among them a path that is empty, ends with `/` or
    /// holds a NUL, refused before git runs.
    pub fn tree_entry_typed(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        let entry = GitVcs::default()
            .tree_entry(&self.repo, &Revision(tree.as_str().to_string()), path)
            .map_err(|error| TreeEntryError::Git(GitError::from(error)))?;
        tree_entry_blob(entry, path)
    }
}

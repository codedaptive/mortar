//! Git::tree_entry: the blob a path names in a tree, with every refusal a GitError. It is Git::tree_entry_typed
//! (git_tree_entry_typed.rs) with its refusal converted by From<TreeEntryError> for GitError. The entry's conversion
//! is covered by tree_entry_blob_tests.rs and the refusal's by git_error_from_tree_entry_error_tests.rs.

use crate::{Git, GitError, Oid};
use std::path::Path;

impl Git {
    /// The same answer as tree_entry_typed, with NotABlob as a GitError with no exit code, no args and its Display
    /// text as stderr (`not a blob: "sub" is a "commit"` for a gitlink). New callers use tree_entry_typed.
    pub fn tree_entry(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, GitError> {
        self.tree_entry_typed(tree, path).map_err(GitError::from)
    }
}

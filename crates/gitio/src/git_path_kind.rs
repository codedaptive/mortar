//! Git::path_kind: what a path names in a tree. It asks ccvcslib's question 46 (`tree_entry`) in the repository with
//! the path as given, and converts the entry's kind with path_kind_from_entry_kind (path_kind_from_entry_kind_tests.rs).

use crate::path_kind_from_entry_kind::path_kind_from_entry_kind;
use crate::{Git, GitError, Oid, PathKind};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;

impl Git {
    /// The kind of entry at `path`, taken from the root of `tree` (a tree or commit id): None when the tree has no such
    /// path; File for a blob (a regular or executable file, or a symlink, which is not followed); Folder for a tree;
    /// Gitlink for a commit entry (a submodule). Unlike tree_entry, a folder is an answer, not a refusal. It reads
    /// only and moves no ref.
    ///
    /// The path is asked as its bytes on macOS and Linux, so a name that is not UTF-8 or starts with `-` is found as
    /// stored. A path that is empty, ends with `/` or holds a NUL is refused before git runs. The path is matched
    /// literally, never as a pattern, and only as git stores it: a spelling git does not store, such as `./file`,
    /// gives None.
    pub fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        Ok(GitVcs::default()
            .tree_entry(&self.repo, &Revision(tree.as_str().to_string()), path)?
            .map(|entry| path_kind_from_entry_kind(entry.kind)))
    }
}

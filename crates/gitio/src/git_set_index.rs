//! Git::set_index: set a folder's own index to a tree, leaving its files and HEAD untouched, and keep a sparse
//! folder's skip-worktree bits. It peels the id to its tree (ccvcslib's question 59, `tree_with_paths`, with no
//! paths, read by peeled_tree) and asks ccvcslib's question 61 (`set_index`) in the folder.

use crate::peeled_tree::peeled_tree;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;

impl Git {
    /// Replaces the index of `folder`, a worktree of this repository, with `tree`; files and HEAD are not touched, and
    /// the same tree again changes nothing. `tree` may be any tree-ish git's read-tree takes (a commit, an annotated
    /// tag, a tree), and its tree is used; an id that names none is git's read-tree failure, before anything is
    /// written. ccvcslib runs `read-tree --reset`, so local edits to the
    /// files never stop it, and an unmerged index is set to `tree` too. A sparse folder (core.sparseCheckout true)
    /// keeps every tracked path outside its cone skip-worktree. The run takes none of this Git value's env, so a
    /// GIT_INDEX_FILE there does not reach it: Git::commit_hooks sets its temporary index with set_hook_index instead.
    pub fn set_index(&self, folder: &Path, tree: &Oid) -> Result<(), GitError> {
        let vcs = GitVcs::default();
        let id = Revision(tree.as_str().to_string());
        Ok(vcs.set_index(folder, &peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))?)?)
    }
}

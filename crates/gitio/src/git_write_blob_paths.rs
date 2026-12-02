//! Git::write_blob_paths: write a tree's version of named paths into a folder. It peels the id to its tree
//! (ccvcslib's question 59, `tree_with_paths`, with no paths, read by peeled_tree) and asks ccvcslib's question 63
//! (`write_paths_from`) in the folder, each path given as text by path_text. cli's tests of `ccwuji resolve` cover
//! it: the named file and its index entry are written, and unrelated index entries stay unchanged; gitio's
//! tests/typed/tree_ish_writes.rs covers it given a commit, an annotated tag, a commit whose text is not UTF-8 and a
//! tree.

use crate::path_text::path_text;
use crate::peeled_tree::peeled_tree;
use crate::{Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::{Path, PathBuf};

impl Git {
    /// Writes `tree`'s version of each of `paths` into the files and the index of `folder`, over local edits; a folder
    /// path writes everything under it, and no file is removed. `tree` may be any tree-ish git's read-tree takes (a
    /// commit, an annotated tag, a tree), and its tree is used; an id that names none is git's read-tree failure,
    /// before anything is written. A path that is not UTF-8, is empty or holds
    /// a NUL is an error before anything is written. A path `tree` lacks is the error "not in tree: <path>", with no
    /// exit code, and then nothing is written. An empty `paths` writes nothing and is Ok. A path starting with '-' is
    /// written as it is.
    pub fn write_blob_paths(&self, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
        let texts = paths.iter().map(|path| path_text(path).map(str::to_string)).collect::<Result<Vec<_>, _>>()?;
        let vcs = GitVcs::default();
        let id = Revision(tree.as_str().to_string());
        Ok(vcs.write_paths_from(folder, &peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))?, &texts)?)
    }
}

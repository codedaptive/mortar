//! Git::folder_move: move a folder's index and files from one tree to another (a two-tree merge), never its HEAD.
//! It peels each id to its tree (ccvcslib's question 59, `tree_with_paths`, with no paths, read by peeled_tree), asks
//! ccvcslib's question 62 (`move_working_copy`) in the folder and reads the answer with folder_move_outcome_from_vcs.
//! join's tests/resolution/folder_trees.rs covers a move between two trees answering Moved and keeping a local edit
//! the move does not touch; folders' tests/folders/moves.rs covers its refusals over an unstaged, a staged and an
//! untracked file in the way; gitio's tests/typed/tree_ish_writes.rs covers a move given commits, annotated tags,
//! commits whose text is not UTF-8, and trees.

use crate::folder_move_outcome_from_vcs::folder_move_outcome_from_vcs;
use crate::peeled_tree::peeled_tree;
use crate::{FolderMoveOutcome, Git, GitError, Oid};
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;

impl Git {
    /// Moves `folder`'s index and files from tree `old` to tree `new`, keeping local edits to paths the move does not
    /// change. Each id may be any tree-ish git's read-tree takes (a commit, an annotated tag, a tree), and its tree is
    /// used; an id that names none is git's read-tree failure, before anything is written. A local edit, staged change
    /// or untracked, not ignored file in the way (in a sparse folder, inside its cone or outside it) is Refused, naming
    /// every path in the way, with nothing changed; HEAD is never moved.
    pub fn folder_move(&self, folder: &Path, old: &Oid, new: &Oid) -> Result<FolderMoveOutcome, GitError> {
        let vcs = GitVcs::default();
        let tree = |id: &Oid| {
            let id = Revision(id.as_str().to_string());
            peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))
        };
        Ok(folder_move_outcome_from_vcs(vcs.move_working_copy(folder, &tree(old)?, &tree(new)?)?))
    }
}

//! FolderMoveOutcome: what moving a folder from one tree to another gave. A declaration only;
//! folder_move_outcome_from_vcs_tests exercises it.

use std::path::PathBuf;

/// The folder moved, or the move was refused and nothing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderMoveOutcome {
    /// The folder's index and files now hold the new tree; local edits to paths the move does not change are kept.
    Moved,
    /// Nothing changed: a local edit, a staged change or an untracked, not ignored file stood in the way. These are
    /// every path in the way, from the top of the folder, sorted, with no repeats and never empty, as ccvcslib
    /// answers them.
    Refused(Vec<PathBuf>),
}

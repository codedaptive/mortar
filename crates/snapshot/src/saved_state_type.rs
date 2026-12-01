//! SavedState: whether a folder's files equal the target's last snapshot, the folder's tree it compared, and the
//! files the size cap refused.
//! A declaration only.

use crate::RefusedFile;
use gitio::Oid;

/// What folder_saved_state answers for a folder and its snapshot target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedState {
    /// The folder's tree, built with the cap as snapshot_folder builds it, equals the target's last snapshot's tree.
    pub saved: bool,
    /// The folder's tree as folder_saved_state builds it: folder_tree with the caller's folders and size cap, so new
    /// files over the cap are left out. It is built without a formatter; snapshot_folder_formatted runs the caller's
    /// formatter before building its tree, so with a formatter a snapshot's tree can differ.
    pub tree: Oid,
    /// Each new file (new against HEAD) over the size cap that the tree leaves out, with its size and the cap, as
    /// SnapshotOutcome.refused reports them.
    pub refused: Vec<RefusedFile>,
}

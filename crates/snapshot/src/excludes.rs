//! Excludes: what a snapshot form's caller leaves out of the folder's tree. A declaration only; excludes_tree
//! builds the tree from each kind.

/// The caller's excludes, by the form that took them.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Excludes<'a> {
    /// The pathspec forms' (save_with_hooks, snapshot, snapshot_formatted, saved_state) git pathspecs, passed to
    /// git as given.
    Pathspecs(&'a [String]),
    /// The folder forms' (save, snapshot_folder, snapshot_folder_formatted, folder_saved_state) folder names, each
    /// left out at any depth.
    Folders(&'a [String]),
}

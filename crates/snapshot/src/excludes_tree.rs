//! excludes_tree: one tree build of folder_tree, from the caller's folder names and the files the size cap refused.
//! No unit test: it only runs git; folder_excludes_tests covers the excludes it passes.
//! The integration tests in tests/snapshot cover it through folder_tree, by snapshot_folder,
//! snapshot_folder_formatted and folder_saved_state: tests/snapshot/forms_excludes.rs, sparse_excludes.rs, caps.rs,
//! sizing_edges.rs and cap_mismatch_race.rs.

use crate::folder_excludes::folder_excludes;
use crate::{RefusedFile, SnapshotError};
use gitio::{Git, Oid};

/// The tree of `git`'s folder from `head`, leaving out the built-in folders and each folder named in `extra_folders`
/// at any depth, and each `refused` file as its one exact path (gitio's snapshot_tree_excluding). Writes tree
/// objects; moves no ref.
pub(crate) fn excludes_tree(
    git: &Git,
    head: &Oid,
    extra_folders: &[String],
    refused: &[RefusedFile],
) -> Result<Oid, SnapshotError> {
    git.snapshot_tree_excluding(head, &folder_excludes(extra_folders, refused)?).map_err(SnapshotError::Git)
}

//! excludes_tree: one tree build of folder_tree, from the caller's excludes and the files the size cap refused.
//! No unit test: it only runs git; snapshot_excludes_tests and capped_excludes_tests cover the Pathspecs form's
//! excludes, and folder_excludes_tests the Folders form's.
//! The integration tests in tests/snapshot cover it through folder_tree: the Pathspecs form through snapshot and
//! saved_state (tests/snapshot/sparse_excludes.rs, caps.rs, sizing_edges.rs, cap_mismatch_race.rs), the Folders form
//! through snapshot_folder, snapshot_folder_formatted and folder_saved_state (tests/snapshot/forms_excludes.rs).

use crate::capped_excludes::capped_excludes;
use crate::excludes::Excludes;
use crate::folder_excludes::folder_excludes;
use crate::snapshot_excludes::snapshot_excludes;
use crate::{RefusedFile, SnapshotError};
use gitio::{Git, Oid};

/// The tree of `git`'s folder from `head`, leaving out the built-in excludes, `excludes` and each `refused` file.
/// Pathspecs go to gitio's snapshot_tree as git pathspecs, each refused file as a literal pathspec; Folders go to
/// gitio's snapshot_tree_excluding as folder names, each refused file as its one exact path. Writes tree objects;
/// moves no ref.
pub(crate) fn excludes_tree(
    git: &Git,
    head: &Oid,
    excludes: Excludes,
    refused: &[RefusedFile],
) -> Result<Oid, SnapshotError> {
    match excludes {
        Excludes::Pathspecs(extra) => git.snapshot_tree(head, &snapshot_excludes(&capped_excludes(extra, refused)?)),
        Excludes::Folders(names) => git.snapshot_tree_excluding(head, &folder_excludes(names, refused)?),
    }
    .map_err(SnapshotError::Git)
}

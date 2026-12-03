//! saved_paths: the paths a save's tree changes against its parent's, with how each changed.
//! No unit test: it only runs git (changed_files, path_kind) and holds no decision of its own; saved_list is its
//! decision and has its tests. The integration tests in tests/snapshot/save_rule_cases.rs read its list through save's
//! outcome and its refusals.

use crate::saved_list::saved_list;
use crate::{SavedPath, SnapshotError};
use gitio::{Git, Oid};

/// The paths whose entry differs between `head_tree` (the parent's tree) and `tree`, each with its kind on both
/// sides handed to saved_list, which decides the change and the order. Reads only; writes nothing.
pub(crate) fn saved_paths(git: &Git, head_tree: &Oid, tree: &Oid) -> Result<Vec<SavedPath>, SnapshotError> {
    let mut entries = Vec::new();
    for path in git.changed_files(head_tree, tree).map_err(SnapshotError::Git)? {
        let before = git.path_kind(head_tree, &path).map_err(SnapshotError::Git)?;
        let after = git.path_kind(tree, &path).map_err(SnapshotError::Git)?;
        entries.push((path, before, after));
    }
    Ok(saved_list(entries))
}

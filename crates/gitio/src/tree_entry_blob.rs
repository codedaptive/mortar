//! tree_entry_blob: ccvcslib's answer to question 46 (`tree_entry`) as the blob id Git::tree_entry_typed returns.

use crate::oid_from_revision::oid_from_revision;
use crate::{EntryKind, Oid, TreeEntryError};
use ccvcslib::{RevisionEntryKind, TreeEntry};
use std::path::Path;

/// No entry is None. A file, an executable file or a link (git stores each as a blob) is its id, a bad id refused as
/// Git. A folder is NotABlob { kind: Tree } and a nested repository NotABlob { kind: Commit }, each carrying `path`.
pub(crate) fn tree_entry_blob(entry: Option<TreeEntry>, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
    let Some(entry) = entry else {
        return Ok(None);
    };
    let kind = match entry.kind {
        RevisionEntryKind::File | RevisionEntryKind::ExecutableFile | RevisionEntryKind::Link => {
            return oid_from_revision(entry.id).map(Some).map_err(TreeEntryError::Git);
        }
        RevisionEntryKind::Folder => EntryKind::Tree,
        RevisionEntryKind::NestedRepository => EntryKind::Commit,
    };
    Err(TreeEntryError::NotABlob { path: path.to_path_buf(), kind })
}

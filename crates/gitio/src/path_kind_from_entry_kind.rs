//! path_kind_from_entry_kind: the kind in ccvcslib's answer to question 46 (`tree_entry`) as gitio's PathKind.

use crate::PathKind;
use ccvcslib::RevisionEntryKind;

/// A file, an executable file or a link (each a blob in git) is File, a folder Folder, a nested repository Gitlink.
pub(crate) fn path_kind_from_entry_kind(kind: RevisionEntryKind) -> PathKind {
    match kind {
        RevisionEntryKind::File | RevisionEntryKind::ExecutableFile | RevisionEntryKind::Link => PathKind::File,
        RevisionEntryKind::Folder => PathKind::Folder,
        RevisionEntryKind::NestedRepository => PathKind::Gitlink,
    }
}

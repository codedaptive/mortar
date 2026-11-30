use ccvcslib::RevisionEntryKind;

use crate::path_kind_from_entry_kind::path_kind_from_entry_kind;
use crate::PathKind;

#[test]
fn converts_entry_kind_to_path_kind() {
    let cases = [
        ("file", RevisionEntryKind::File, PathKind::File),
        ("executable", RevisionEntryKind::ExecutableFile, PathKind::File),
        ("link", RevisionEntryKind::Link, PathKind::File),
        ("folder", RevisionEntryKind::Folder, PathKind::Folder),
        ("nested repository", RevisionEntryKind::NestedRepository, PathKind::Gitlink),
    ];
    for (name, input, expected) in cases {
        assert_eq!(path_kind_from_entry_kind(input), expected, "{name}");
    }
}

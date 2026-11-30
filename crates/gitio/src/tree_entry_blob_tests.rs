use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind, TreeEntry};

use crate::tree_entry_blob::tree_entry_blob;
use crate::{EntryKind, Oid, TreeEntryError};

#[test]
fn converts_tree_entry_to_blob() {
    use RevisionEntryKind::{ExecutableFile, File, Folder, Link, NestedRepository};

    let id = "1111111111111111111111111111111111111111";
    let cases = [
        ("absent", None, Ok(None)),
        ("file", Some((File, id)), Ok(Some("1111111111111111111111111111111111111111"))),
        ("executable", Some((ExecutableFile, id)), Ok(Some("1111111111111111111111111111111111111111"))),
        ("link", Some((Link, id)), Ok(Some("1111111111111111111111111111111111111111"))),
        ("folder", Some((Folder, id)), Err(Some(EntryKind::Tree))),
        ("nested repository", Some((NestedRepository, id)), Err(Some(EntryKind::Commit))),
        ("bad file id", Some((File, "bad")), Err(None)),
    ];
    for (name, entry, expected) in cases {
        let entry = entry.map(|(kind, id)| TreeEntry { id: Revision(id.into()), kind });
        let actual = tree_entry_blob(entry, Path::new("dir/a b"));
        match expected {
            Ok(expected) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), expected.map(|id| Oid::parse(id).unwrap()), "{name}"),
            Err(Some(kind)) => assert_eq!(actual, Err(TreeEntryError::NotABlob { path: "dir/a b".into(), kind }), "{name}"),
            Err(None) => assert!(matches!(actual, Err(TreeEntryError::Git(_))), "{name}: {actual:?}"),
        }
    }
}

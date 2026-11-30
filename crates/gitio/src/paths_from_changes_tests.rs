use std::path::PathBuf;

use ccvcslib::{ChangeKind, ChangedPath};

use crate::paths_from_changes::paths_from_changes;

#[test]
fn converts_changed_paths() {
    let cases = [
        ("empty", vec![], vec![]),
        (
            "changes stay ordered",
            vec![
                ChangedPath { path: "added".into(), kind: ChangeKind::Added },
                ChangedPath { path: "changed".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "deleted".into(), kind: ChangeKind::Deleted },
            ],
            vec![PathBuf::from("added"), PathBuf::from("changed"), PathBuf::from("deleted")],
        ),
        (
            "special path characters",
            vec![ChangedPath { path: "-dir/a b\nc".into(), kind: ChangeKind::Added }],
            vec![PathBuf::from("-dir/a b\nc")],
        ),
    ];
    for (name, changes, expected) in cases {
        assert_eq!(paths_from_changes(changes), expected, "{name}");
    }
}

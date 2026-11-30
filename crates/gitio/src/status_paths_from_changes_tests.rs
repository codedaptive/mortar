use ccvcslib::WorkingCopyChanges;

use crate::StatusPaths;

#[test]
fn converts_working_copy_changes() {
    let cases = [
        ("empty", WorkingCopyChanges::default(), StatusPaths::default()),
        (
            "all lists retain their order",
            WorkingCopyChanges {
                changed: vec!["changed-z".into(), "changed-a".into()],
                untracked: vec!["untracked-z".into(), "untracked-a".into()],
                conflicted: vec!["conflicted-z".into(), "conflicted-a".into()],
            },
            StatusPaths {
                changed: vec!["changed-z".into(), "changed-a".into()],
                untracked: vec!["untracked-z".into(), "untracked-a".into()],
                conflicted: vec!["conflicted-z".into(), "conflicted-a".into()],
            },
        ),
    ];
    for (name, changes, expected) in cases {
        assert_eq!(StatusPaths::from(changes), expected, "{name}");
    }
}

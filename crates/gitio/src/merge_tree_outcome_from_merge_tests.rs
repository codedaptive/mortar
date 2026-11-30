use crate::merge_tree_outcome_from_merge::merge_tree_outcome_from_merge;
use crate::{MergeTreeOutcome, Oid};
use ccvcslib::{MergeOutcome, Revision};
use std::path::PathBuf;

const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn converts_merge_outcomes() {
    let tree = || Revision(TREE.into());
    let oid = || Oid::parse(TREE).unwrap();
    let cases = [
        ("clean", MergeOutcome::Clean { tree: tree() }, MergeTreeOutcome::Clean(oid())),
        (
            "conflicted keeps path order",
            MergeOutcome::Conflicted { tree: tree(), paths: vec!["z.txt".into(), "a/b c.md".into()] },
            MergeTreeOutcome::Conflicted {
                tree: oid(),
                files: vec![PathBuf::from("z.txt"), PathBuf::from("a/b c.md")],
            },
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(merge_tree_outcome_from_merge(outcome), Ok(expected), "{name}");
    }
}

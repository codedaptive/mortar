use crate::index_tree_from_outcome::index_tree_from_outcome;
use crate::{IndexTreeError, Oid};
use ccvcslib::{IndexTreeOutcome, Revision};
use std::path::PathBuf;

const TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

#[test]
fn converts_index_tree_outcomes() {
    let cases = [
        ("tree", IndexTreeOutcome::Tree(Revision(TREE.into())), Ok(Oid::parse(TREE).unwrap())),
        (
            "unmerged keeps path order",
            IndexTreeOutcome::Unmerged(vec!["z.txt".into(), "sub/a.txt".into()]),
            Err(IndexTreeError::Unmerged { paths: vec![PathBuf::from("z.txt"), PathBuf::from("sub/a.txt")] }),
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(index_tree_from_outcome(outcome), expected, "{name}");
    }
}

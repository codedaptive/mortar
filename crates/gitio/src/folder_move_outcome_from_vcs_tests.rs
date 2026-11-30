use crate::folder_move_outcome_from_vcs::folder_move_outcome_from_vcs;
use crate::FolderMoveOutcome;
use ccvcslib::MoveOutcome;
use std::path::PathBuf;

#[test]
fn converts_move_outcomes() {
    let refused = |paths: &[&str]| MoveOutcome::Refused { paths: paths.iter().map(|p| p.to_string()).collect() };
    let cases = [
        ("moved", MoveOutcome::Moved, FolderMoveOutcome::Moved),
        ("one path", refused(&["a.txt"]), FolderMoveOutcome::Refused(vec![PathBuf::from("a.txt")])),
        (
            "several paths, order kept",
            refused(&["b/x", "a.txt", "c d"]),
            FolderMoveOutcome::Refused(vec![PathBuf::from("b/x"), PathBuf::from("a.txt"), PathBuf::from("c d")]),
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(folder_move_outcome_from_vcs(outcome), expected, "{name}");
    }
}

use ccvcslib::MoveRefsOutcome;

use crate::update_refs_outcome_from_move::update_refs_outcome_from_move;
use crate::UpdateRefsOutcome;

#[test]
fn converts_move_outcomes() {
    let cases = [
        ("moved", MoveRefsOutcome::Moved, UpdateRefsOutcome::Updated),
        (
            "stale",
            MoveRefsOutcome::Stale { name: "refs/heads/z-stale".into() },
            UpdateRefsOutcome::Stale { refname: "refs/heads/z-stale".into() },
        ),
    ];
    for (name, outcome, expected) in cases {
        assert_eq!(update_refs_outcome_from_move(outcome), expected, "{name}");
    }
}

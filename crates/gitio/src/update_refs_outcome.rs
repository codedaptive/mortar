//! UpdateRefsOutcome: what an all-or-nothing ref update did. A declaration only;
//! update_refs_outcome_from_move_tests exercises it.

/// Every ref moved, or one ref was not at its expected value and nothing moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateRefsOutcome {
    /// Every ref moved.
    Updated,
    /// This ref was not at its expected value, and nothing moved.
    Stale { refname: String },
}

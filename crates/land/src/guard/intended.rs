//! intended: whether the open intent lists one move. No sibling unit test: guard_decide_tests covers it through
//! guard_decide (wrong old, wrong new, zero old against None and Some, deletions), and
//! guard_decide_with_evidence_tests through the evidence ref creations of guard_decide_with_evidence.

use gitio::Oid;
use oplog::RefMove;

use super::is_zero::is_zero;

/// Whether the intent lists exactly this move. Git writes an all-zero old for a ref that does not exist yet, which
/// a RefMove says with `old: None`; an all-zero new is a deletion and must match the intent's zero `new`.
pub(crate) fn intended(moves: &[RefMove], refname: &str, old: Oid, new: Oid) -> bool {
    let old = (!is_zero(&old)).then_some(old);
    moves.iter().any(|m| m.refname == refname && m.old == old && m.new == new)
}

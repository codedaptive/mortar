//! PushLease: what a pushed ref must hold on the remote for the push to move it. A declaration only;
//! ref_pushes_from_push_refs_tests exercises it.

use crate::Oid;

/// The check git makes on the remote's current value of one ref before moving it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushLease {
    /// No check: git's fast-forward rule alone decides, so a move that is not a fast-forward is refused. A delete
    /// under it is refused before git runs.
    Unleased,
    /// The ref must not exist on the remote; an existing ref is refused as a stale lease. A delete under it is
    /// refused before git runs.
    Absent,
    /// The ref must hold this value on the remote; then any move, or a delete, is allowed.
    At(Oid),
}

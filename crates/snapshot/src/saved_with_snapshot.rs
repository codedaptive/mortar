//! SavedWithSnapshot: what a save_from_snapshot_with_hooks or save_through call left behind. A declaration only;
//! saved_with_snapshot_from_tests builds it.

use crate::SaveOutcome;

/// What save_from_snapshot_with_hooks and save_through answer: the save's outcome, and whether the call's own
/// snapshot step moved the snapshot ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedWithSnapshot {
    /// What save_with_hooks returns for the same call.
    pub outcome: SaveOutcome,
    /// Whether save_through's snapshot step wrote a snapshot commit and moved the target's snapshot ref (false: the
    /// tree equalled the last snapshot's and nothing was written). The snapshot step runs, and can move the ref, on
    /// both of the save's Ok paths, including the one that writes no save commit. save_from_snapshot_with_hooks
    /// takes no snapshot, so it is always false there, though the caller's own snapshot call may have moved the ref.
    pub snapshot_written: bool,
}

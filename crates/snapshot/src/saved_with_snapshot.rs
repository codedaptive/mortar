//! SavedWithSnapshot: what a save_from_snapshot call, or save_snapshot_onto for save, left behind.
//! A declaration only; saved_with_snapshot_from_tests builds it.

use crate::SaveOutcome;

/// What save_from_snapshot and save_snapshot_onto answer: the save's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedWithSnapshot {
    /// What save returns for the same call.
    pub outcome: SaveOutcome,
}

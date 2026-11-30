//! SavedWithSnapshot: what a save_from_snapshot_with_hooks, save_from_snapshot or save_through call left behind.
//! A declaration only; saved_with_snapshot_from_tests builds it.

use crate::SaveOutcome;

/// What save_from_snapshot_with_hooks, save_from_snapshot and save_through answer: the save's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedWithSnapshot {
    /// What save_with_hooks returns for the same call.
    pub outcome: SaveOutcome,
}

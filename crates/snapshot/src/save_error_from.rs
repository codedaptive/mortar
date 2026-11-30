//! SaveError from a SnapshotError, which becomes Snapshot unchanged, so `?` carries the save steps' errors.
//! save_error_from_tests covers it.

use crate::{SaveError, SnapshotError};

impl From<SnapshotError> for SaveError {
    /// The error unchanged, as Snapshot.
    fn from(error: SnapshotError) -> Self {
        SaveError::Snapshot(error)
    }
}

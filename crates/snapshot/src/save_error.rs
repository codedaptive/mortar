//! SaveError: why save or save_from_snapshot did not save. A declaration and its From only, with no
//! std::error::Error impl as SnapshotError has none: its Display is save_error_display, tested per variant in
//! save_error_display_tests.rs. The integration tests in tests/snapshot/forms_save.rs get HookRefused (listed in
//! save.rs).

use crate::SnapshotError;

/// Derives Debug only, as SnapshotError does.
#[derive(Debug)]
pub enum SaveError {
    /// Any SnapshotError the save's steps give (the errors save and save_from_snapshot name), unchanged.
    Snapshot(SnapshotError),
    /// A pre-commit or commit-msg hook refused the save's commit: no save commit was written, no branch moved, no
    /// save op was logged and the folder's index is as it was; a snapshot step that wrote keeps its snapshot ref and
    /// its op. The refusal carries the hook's name, exit code (128 plus the signal for a hook killed by one) and its
    /// stdout then stderr as one text.
    HookRefused(gitio::HookedCommitRefusal),
}

impl From<SnapshotError> for SaveError {
    fn from(error: SnapshotError) -> Self {
        SaveError::Snapshot(error)
    }
}

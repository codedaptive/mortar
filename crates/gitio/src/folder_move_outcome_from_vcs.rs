//! folder_move_outcome_from_vcs: ccvcslib's MoveOutcome (question 62) as gitio's FolderMoveOutcome.

use crate::FolderMoveOutcome;
use ccvcslib::MoveOutcome;
use std::path::PathBuf;

/// Moved as Moved; Refused with each of its paths as a PathBuf, in the same order.
pub(crate) fn folder_move_outcome_from_vcs(outcome: MoveOutcome) -> FolderMoveOutcome {
    match outcome {
        MoveOutcome::Moved => FolderMoveOutcome::Moved,
        MoveOutcome::Refused { paths } => FolderMoveOutcome::Refused(paths.into_iter().map(PathBuf::from).collect()),
    }
}

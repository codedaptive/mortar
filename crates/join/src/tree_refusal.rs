//! tree_refusal: resolve's refusal for a failed build of the resolved tree, chosen by gitio's
//! TreeWithPathsAnswerError. tree_refusal_tests covers every rule.

use crate::JoinRunError;
use gitio::{TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;

/// Maps a failure of tree_with_paths_answered over `files` (both callers pass the paths they asked for, and gitio
/// names each path as the caller gave it):
/// - FolderInFrom or FolderInBase is ConflictedPathIsFolder naming that path;
/// - Overlap is ConflictedPathRefused naming whichever of its two paths comes first in `files` (None if neither is
///   there);
/// - NotAsStored or Unusable is ConflictedPathRefused naming its path;
/// - Unreadable (an answer from git ccvcslib could not use) is ConflictedPathRefused naming no path, its message as
///   the reason;
/// - Git is Git, unchanged.
///
/// Each ConflictedPathRefused from a refusal keeps the refusal's Display text as its reason.
pub(crate) fn tree_refusal(error: TreeWithPathsAnswerError, files: &[PathBuf]) -> JoinRunError {
    let refusal = match error {
        TreeWithPathsAnswerError::Unreadable { message } => {
            return JoinRunError::ConflictedPathRefused { path: None, reason: message };
        }
        TreeWithPathsAnswerError::Git(error) => return JoinRunError::Git(error),
        TreeWithPathsAnswerError::Refused(refusal) => refusal,
    };
    let path = match &refusal {
        TreeWithPathsRefusal::FolderInFrom { path } | TreeWithPathsRefusal::FolderInBase { path } => {
            return JoinRunError::ConflictedPathIsFolder { path: path.clone() };
        }
        TreeWithPathsRefusal::Overlap { folder, inner } => {
            files.iter().find(|file| *file == folder || *file == inner).cloned()
        }
        TreeWithPathsRefusal::NotAsStored { path } | TreeWithPathsRefusal::Unusable { path } => Some(path.clone()),
    };
    JoinRunError::ConflictedPathRefused { path, reason: refusal.to_string() }
}

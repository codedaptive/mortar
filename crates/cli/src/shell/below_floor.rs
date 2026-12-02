//! The below-floor git refusal the shell's tests feed to the floor check and its report.

use gitio::GitError;

/// The refusal gitio gives for git 2.45.2, below the 2.46 floor.
pub(super) fn below_floor() -> GitError {
    GitError::refusal(Vec::new(), "git 2.45.2 found; ccwuji needs git 2.46 or newer")
}

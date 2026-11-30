//! replay_available_from_vcs: ccvcslib's answer to question 56 (`can_replay`) as Git::replay_available's.

use crate::GitError;
use ccvcslib::VcsError;

/// The answer unchanged; Failed with exit status 129 is Ok(false); any other error as GitError.
pub(crate) fn replay_available_from_vcs(answer: Result<bool, VcsError>) -> Result<bool, GitError> {
    match answer {
        // A git (or a shim standing in for it) that exits 129 to `replay -h` without printing replay's usage has no
        // replay that can be used. ccvcslib's read_replay_usage reads that exit as Failed; gitio answers false, which
        // join's fallback to its own rebase relies on.
        Err(VcsError::Failed(failure)) if failure.exit_status == Some(129) => Ok(false),
        answer => Ok(answer?),
    }
}

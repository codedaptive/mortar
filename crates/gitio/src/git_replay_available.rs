//! Git::replay_available: whether this git has a replay that `replay` can use. It asks ccvcslib's question 56
//! (`can_replay`) in the repository and reads the answer with replay_available_from_vcs.

use crate::replay_available_from_vcs::replay_available_from_vcs;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// True for any git with a `replay` command, with or without `--ref-action` (a replay without it prints its ref
    /// moves by default, which `replay` reads). False for a git without one, and for a git that exits 129 to
    /// `replay -h` without printing replay's usage. ccvcslib keeps a found or missing replay with the git program path
    /// it came from for the life of the process, so a later change to that program is not seen; the exit 129 answer
    /// is not kept and is asked again on the next call.
    pub fn replay_available(&self) -> Result<bool, GitError> {
        replay_available_from_vcs(GitVcs::default().can_replay(&self.repo))
    }
}

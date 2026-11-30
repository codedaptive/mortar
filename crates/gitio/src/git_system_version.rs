//! Git::system_version: the installed git's version, and whether it meets the write floor. It asks ccvcslib's
//! question 71 (`system_version`) in the repository and copies its two fields across. It only converts, so it has no
//! unit tests.

use crate::{Git, GitError, SystemVersion};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The version `git version` reports, vendor suffix kept, and whether it is at least the write floor, 2.46.0.
    /// A git below the floor is an answer, not an error: a caller that needs the floor refuses on `meets_write_floor`. Output that cannot be
    /// read as a version is an error with no code naming the line.
    pub fn system_version(&self) -> Result<SystemVersion, GitError> {
        let answer = GitVcs::default().system_version(&self.repo)?;
        Ok(SystemVersion { found: answer.found, meets_write_floor: answer.meets_write_floor })
    }
}

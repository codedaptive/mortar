//! Git::version: the installed git's release, checked against ccwuji's floor.

use crate::{Git, GitError, Version};

impl Git {
    /// Asks `system_version` (ccvcslib's question 71) and reads the release from the text git reported. The floor
    /// check is question 71's `meets_write_floor`: when it is false the answer is a refusal with no code and no args
    /// naming the release found and the floor ("git 2.45.4 found; ccwuji needs git 2.46 or newer"). A reply
    /// ccvcslib cannot read is its error; a release it reads that `Version::parse` refuses (a suffix on a number,
    /// such as `2.47.0-rc1`) is parse's refusal naming the text, whether or not it meets the floor.
    pub fn version(&self) -> Result<Version, GitError> {
        let answer = self.system_version()?;
        // `found` is the text after `git version `, trimmed; parse reads that same line, so it is put back together.
        let release = Version::parse(format!("git version {}", answer.found).as_bytes())?;
        if answer.meets_write_floor {
            Ok(release)
        } else {
            Err(release.floor_refusal())
        }
    }
}

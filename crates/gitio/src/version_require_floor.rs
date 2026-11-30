//! Version::require_floor: refuse a git too old for mortar.

use crate::{GitError, Version};

impl Version {
    /// The version itself when it is at least `Version::FLOOR`; else a refusal naming the version found and the
    /// floor's major.minor.
    pub fn require_floor(self) -> Result<Version, GitError> {
        if self >= Version::FLOOR {
            return Ok(self);
        }
        Err(self.floor_refusal())
    }
}

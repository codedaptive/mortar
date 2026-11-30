//! Version::floor_refusal: the refusal for a git below mortar's floor, shared by Version::require_floor and
//! Git::version so both say the same thing. Its text is proven through require_floor's tests.

use crate::{GitError, Version};

impl Version {
    /// A refusal with no code and no args naming this version (major.minor.patch) and the floor's major.minor.
    pub(crate) fn floor_refusal(self) -> GitError {
        GitError::refusal(
            Vec::new(),
            format!(
                "git {}.{}.{} found; mortar needs git {}.{} or newer",
                self.major,
                self.minor,
                self.patch,
                Version::FLOOR.major,
                Version::FLOOR.minor
            ),
        )
    }
}

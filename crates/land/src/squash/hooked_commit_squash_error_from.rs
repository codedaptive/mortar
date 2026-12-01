//! HookedCommitSquashError from a SquashError, so `?` carries squash_with_commit_hooks' SquashError refusals.
//! hooked_commit_squash_error_from_tests covers it.

use crate::squash::{HookedCommitSquashError, SquashError};

impl From<SquashError> for HookedCommitSquashError {
    /// The refusal unchanged, as Squash.
    fn from(error: SquashError) -> Self {
        HookedCommitSquashError::Squash(error)
    }
}

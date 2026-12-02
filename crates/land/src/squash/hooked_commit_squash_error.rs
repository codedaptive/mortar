//! HookedCommitSquashError: why squash_with_commit_hooks was refused. A declaration only, with no behaviour of its
//! own to test, so no sibling test; tests/squash_zit/commit_hook_cases.rs exercises Refused and Unreadable,
//! hooked_commit_squash_error_from_tests the Squash arm.

use crate::squash::SquashError;

/// A squash_with_commit_hooks refusal. Debug only: SquashError is neither Clone nor Eq.
#[derive(Debug)]
pub enum HookedCommitSquashError {
    /// Every other refusal, the SquashError as the squash made it.
    Squash(SquashError),
    /// pre-commit or commit-msg refused the squash commit: nothing committed, no op.
    Refused(gitio::HookedCommitRefusal),
    /// The message the hooks left does not read back as this squash: `part` is Wuji-Change-Id when a Change-Id
    /// value of the spelling oplog's pick reads (Wuji-Change-Id, or the old Mortar-Change-Id only when no Wuji one
    /// is there) is malformed; else the first written trailer
    /// (in written order: Wuji-Change-Id, Wuji-Zone, Wuji-Squash-Of) whose last value there is missing or
    /// differs; else "requests". `message` is the hooked text. The hooked commit is left unreachable; no ref, no op.
    Unreadable { part: String, message: String },
}

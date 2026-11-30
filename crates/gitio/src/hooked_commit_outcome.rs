//! HookedCommitOutcome: the answer of Git::commit_with_hooks. A declaration only;
//! hooked_commit_outcome_from_vcs_tests exercises it.

use crate::{HookedCommitRefusal, Oid};

/// A commit made only once the repository's pre-commit and commit-msg hooks ran on it and neither refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookedCommitOutcome {
    /// Both hooks passed or were skipped: `commit` holds the tree and parents asked for and `message`, the message
    /// as commit-msg left it, so the caller can read its trailers. No ref moved; a caller that does not use the
    /// commit leaves it unreachable, for git's gc to reap.
    Committed { commit: Oid, message: String },
    /// A hook exited non-zero; nothing was committed.
    Refused(HookedCommitRefusal),
}

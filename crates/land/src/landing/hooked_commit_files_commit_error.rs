//! HookedCommitFilesCommitError: why commit_files_with_commit_hooks was refused. A declaration only, with no sibling
//! test; tests/commit_files_zit/commit_hooks.rs exercises Refused, hooked_commit_files_commit_error_from_tests and
//! hooked_commit_files_commit_error_from_failure_tests the arms each From makes.

use crate::landing::CommitFilesError;

/// A commit_files_with_commit_hooks refusal. Debug only: CommitFilesError is neither Clone nor Eq.
#[derive(Debug)]
pub enum HookedCommitFilesCommitError {
    /// A CommitFilesError: commit_files_with_commit_hooks' refusals, and snapshot's as Paths.
    CommitFiles(CommitFilesError),
    /// pre-commit or commit-msg refused the commit, its code 128 plus the signal for a hook killed by one: no commit,
    /// no landing-state write, no op, integration unmoved, the folder's index untouched.
    Refused(gitio::HookedCommitRefusal),
}

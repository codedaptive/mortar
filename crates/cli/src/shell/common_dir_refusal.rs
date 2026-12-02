//! What the rename's move does when git cannot name the common dir before its first step.
//! Unit tests: shell/common_dir_refusal_tests.

use std::path::Path;

use gitio::GitError;

use crate::context::{repository_error, repository_report, ContextError};
use crate::report::Report;

/// Git ran and refused (an exit code), which repository_error reads as no repository: the move is skipped (None);
/// the verb then runs git itself and refuses through repository_error. Git did not run, or the common dir it named
/// could not be resolved (no exit code): Some(repository_report), a failure (exit 5) naming git's error.
pub(crate) fn common_dir_refusal(verb: &str, cwd: &Path, error: GitError) -> Option<Report> {
    match repository_error(cwd, error) {
        ContextError::NotARepository { .. } => None,
        other => Some(repository_report(verb, &other)),
    }
}

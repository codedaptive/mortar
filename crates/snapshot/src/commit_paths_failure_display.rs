//! Display for CommitPathsFailure: CommitPathsError's own sentence, or one naming the refusing hook. The hook's
//! output is for the caller to show. commit_paths_failure_display_tests.rs checks every variant's text.

use crate::hooked_refusal_text::hooked_refusal_text;
use crate::CommitPathsFailure;
use std::fmt;

impl fmt::Display for CommitPathsFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommitPathsFailure::Paths(error) => write!(f, "{error}"),
            CommitPathsFailure::HookRefused(refusal) => {
                write!(f, "{}; no commit was written", hooked_refusal_text(refusal))
            }
        }
    }
}

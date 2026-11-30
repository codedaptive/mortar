//! Display for TreeWithPathsAnswerError: the refusal's reason, the unusable answer's words, or the git error as
//! GitError shows it.
//! Its tests are ZUTs in tree_with_paths_answer_error_display_tests.rs: Display only formats, so they use only pure
//! code of the kit.

use crate::TreeWithPathsAnswerError;
use std::fmt;

impl fmt::Display for TreeWithPathsAnswerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TreeWithPathsAnswerError::Refused(refusal) => fmt::Display::fmt(refusal, f),
            TreeWithPathsAnswerError::Unreadable { message } => write!(f, "git's answer could not be used: {message}"),
            TreeWithPathsAnswerError::Git(error) => fmt::Display::fmt(error, f),
        }
    }
}

//! Display for SaveError: SnapshotError's own sentence, or one naming the refusing hook. The hook's output is for
//! the caller to show. save_error_display_tests.rs checks every variant's text.

use crate::hooked_refusal_text::hooked_refusal_text;
use crate::SaveError;
use std::fmt;

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Snapshot(error) => write!(f, "{error}"),
            SaveError::HookRefused(refusal) => {
                write!(f, "{}; no save commit was written and no branch moved", hooked_refusal_text(refusal))
            }
        }
    }
}

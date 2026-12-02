//! hooked_squash_error_report: the report of ccwuji squash when land's squash_with_commit_hooks refused, in the cli's
//! words.

use land::HookedCommitSquashError;

use super::{landing_refusal, squash_error_report};
use crate::report::{hooked_commit_refusal_report, Report};

/// A refusing hook commits nothing, so neither a squash commit nor a ref is there.
const NOTHING_WRITTEN: &str = "no squash commit was written and no ref moved";
/// An unreadable hooked message leaves its hooked commit written but unreachable: no ref moved.
const NO_REF_MOVED: &str = "no ref moved";

/// - Squash: squash_error_report's report of the error.
/// - Refused: hooked_commit_refusal_report, with the line that no squash commit was written and no ref moved.
/// - Unreadable: refused (exit 3, no fields), naming the part of the hooked message that does not read back, then
///   the line that no ref moved; the hooked message itself is not printed, since a hook can make it any length.
pub(crate) fn hooked_squash_error_report(verb: &str, error: &HookedCommitSquashError) -> Report {
    match error {
        HookedCommitSquashError::Squash(error) => squash_error_report(verb, error),
        HookedCommitSquashError::Refused(refusal) => hooked_commit_refusal_report(verb, refusal, NOTHING_WRITTEN),
        HookedCommitSquashError::Unreadable { part, message: _ } => landing_refusal(
            verb,
            vec![
                format!("the commit hooks left a squash message whose {part} does not read back"),
                NO_REF_MOVED.to_string(),
            ],
            "whoever maintains the commit-msg hook",
            "repeat ccwuji squash; if it fails again, the commit message part named is unreadable".to_string(),
        ),
    }
}

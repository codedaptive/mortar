//! The report of a landing verb stopped by land's landing state, in the cli's own words: no io or git error text is
//! printed: the path is named, with land's reason for a corrupt file, and a git failure names the repository.

use land::LandingStateError;

use super::landing_refusal;
use crate::report::{failure_report, Report};

/// Git: failure_report (exit 5) naming the repository git ran in, with no git text. Read, Write and Remove:
/// failure_report (exit 5) naming the path that failed. Corrupt: refused (exit 3, no fields), owner "the landing in
/// flight", next to mend or remove the file by hand, then repeat.
pub fn landing_state_error_report(verb: &str, error: &LandingStateError) -> Report {
    match error {
        LandingStateError::Git { path, .. } => {
            failure_report(verb, &format!("finding the git directory of {} failed", path.display()))
        }
        LandingStateError::Read { path, .. } => failure_report(verb, &format!("reading {} failed", path.display())),
        LandingStateError::Write { path, .. } => failure_report(verb, &format!("writing {} failed", path.display())),
        LandingStateError::Remove { path, .. } => {
            failure_report(verb, &format!("removing {} failed", path.display()))
        }
        LandingStateError::Corrupt { path, reason } => landing_refusal(
            verb,
            vec![format!("{} is not a landing state Mortar wrote: {reason}", path.display())],
            "the landing in flight",
            format!("mend or remove {} by hand, then repeat the same command", path.display()),
        ),
    }
}

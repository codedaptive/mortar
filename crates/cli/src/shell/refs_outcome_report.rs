//! What the rename's refs step (SPEC-oplog "The rename's move", step 3) answered, as a report when it stops the verb.
//! Unit tests: shell/refs_outcome_report_tests.

use oplog::ApplyOutcome;

use crate::report::{failure_report, Report};

/// None when there were no old refs, or the refs moved (Done) or had moved already (Repeated); the verb runs.
/// Failed (a ref was not at its expected value, nothing moved): failure_report (exit 5) saying so; a repeat moves
/// them.
pub(crate) fn refs_outcome_report(verb: &str, outcome: &Option<ApplyOutcome>) -> Option<Report> {
    match outcome {
        None | Some(ApplyOutcome::Done(_) | ApplyOutcome::Repeated(_)) => None,
        Some(ApplyOutcome::Failed(_)) => Some(failure_report(
            verb,
            "a ref under refs/mortar or refs/mortar-backup moved while the rename's move ran; nothing moved",
        )),
    }
}

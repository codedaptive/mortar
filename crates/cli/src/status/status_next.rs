//! status_next: the one next step `ccwuji status` gives in a request folder; an attempt folder's is attempt_next.

use super::{StatusPhase, StatusState};
use crate::join::MoveCause;

/// The step for StatusPhase's phase of the state: a stalled folder move is finished by `ccwuji undo` when an undo
/// left it and by `ccwuji join` when a rebase did; a paused join by `ccwuji resolve`; unsaved work by
/// `ccwuji save "<sentence>"`; a saved folder with no work yet (its branch still at its base) by making its change,
/// then `ccwuji save`; other saved work not yet joined by `ccwuji join`; a joined request waits for the zone's
/// tests.
pub fn status_next(state: &StatusState) -> String {
    match StatusPhase::from(state) {
        StatusPhase::Stalled => match state.stalled.as_ref().map(|stalled| stalled.cause) {
            Some(MoveCause::Undo) => "ccwuji undo",
            Some(MoveCause::Rebase) | None => "ccwuji join",
        },
        StatusPhase::Paused => "ccwuji resolve",
        StatusPhase::Unsaved => "ccwuji save \"<sentence>\"",
        StatusPhase::Saved if state.no_work_yet => "make your change, then ccwuji save",
        StatusPhase::Saved => "ccwuji join",
        StatusPhase::Joined => "wait for the zone's tests",
    }
    .to_string()
}

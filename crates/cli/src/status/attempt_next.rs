//! attempt_next: the one next step `ccwuji status` gives in an attempt folder.

use super::StatusState;

/// Unsaved work is saved to the attempt's own branch with `ccwuji save "<sentence>"`, whatever else holds (a
/// stalled move or a paused join included), so the harness never weighs an attempt whose work is not saved. A saved
/// attempt with no work yet (its try branch still at its base) makes its change, then `ccwuji save`. Other
/// saved work waits for the harness, which keeps or drops the attempts. An attempt never joins or resolves: that is the
/// request's, after the harness keeps one attempt.
pub fn attempt_next(state: &StatusState) -> String {
    match (state.saved, state.no_work_yet) {
        (false, _) => "ccwuji save \"<sentence>\"",
        (true, true) => "make your change, then ccwuji save",
        (true, false) => "wait for the harness to keep or drop the attempts",
    }
    .to_string()
}

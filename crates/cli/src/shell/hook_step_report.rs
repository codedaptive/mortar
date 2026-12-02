//! The report of a verb whose rename's hook step (SPEC-oplog "The rename's move", step 2: land's
//! rewrite_old_guard_hooks) stopped.
//! Unit tests: shell/hook_step_report_tests.

use land::GuardError;

use crate::guard::guard_error_report;
use crate::report::Report;

/// guard_error_report's answer in the cli's own words, under the verb that ran the move rather than "guard".
pub(crate) fn hook_step_report(verb: &str, error: &GuardError) -> Report {
    Report { verb: verb.to_string(), ..guard_error_report(error) }
}

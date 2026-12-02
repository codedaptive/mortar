//! restore_failed_report: the report of `ccwuji undo` when join's restore_join_state refused after the oplog undo had
//! already moved the ref.
//! restore_failed_report_tests covers each refusal, running restore_why, which is pure on those errors, inside.
//! The Git case, a_git_failure_is_a_refusal_too, runs gitio's GitError Display there too.

use ::join::JoinRunError;

use super::restore_why;
use crate::report::{ExitCode, OutValue, Report};

/// Every error is exit 3 "refused": op `undone_op` was undone by op `undo_op` but the paused join was not put back,
/// then the why lines. The next step is ccwuji undo, whose repeat runs the restore again and finishes it.
pub fn restore_failed_report(error: &JoinRunError, undone_op: &str, undo_op: &str) -> Report {
    let mut lines = vec![format!("op {undone_op} was undone by op {undo_op}; the paused join was not put back")];
    lines.extend(restore_why(error));
    Report {
        verb: "undo".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: None,
        next: "ccwuji undo".to_string(),
        fields: vec![
            ("undone_op".to_string(), OutValue::Text(undone_op.to_string())),
            ("undo_op".to_string(), OutValue::Text(undo_op.to_string())),
        ],
    }
}

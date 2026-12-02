//! apply_failure: The report when an install step failed and nothing went unrecorded: whatever was made or placed
//! before it is in the record.
//! Pure: builds the report from its arguments; apply_failure_tests pins its text.

use crate::report::{ExitCode, Report};

use super::RecordItem;

/// Exit Failure, outcome "failed": `error`, then each of `items` (what was made and placed, all in the record) as
/// one that `ccwuji uninstall` can remove, so the next step is a repeat to finish or `ccwuji uninstall`.
/// With no items, nothing was applied or made, so the next step is the same command again.
pub fn apply_failure(error: &str, items: &[RecordItem]) -> Report {
    let (lines, next) = if items.is_empty() {
        (vec!["no step was applied and no folder was made".to_string()], "repeat the same command".to_string())
    } else {
        (
            items
                .iter()
                .map(|item| {
                    let (RecordItem::File { path, .. } | RecordItem::Dir { path }) = item;
                    format!("recorded, so ccwuji uninstall can remove it: {}", path.display())
                })
                .collect(),
            "once the failure above is fixed, repeat the same command to finish the install, or run ccwuji \
             uninstall to remove what was placed"
                .to_string(),
        )
    };
    Report {
        verb: "install".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: [error.to_string()].into_iter().chain(lines).collect(),
        owner: None,
        next,
        fields: Vec::new(),
    }
}

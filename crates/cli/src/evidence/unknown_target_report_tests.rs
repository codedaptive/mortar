//! unknown_target_report: a word naming no commit refused by name.

use super::unknown_target_report;
use crate::report::{ExitCode, Report};

#[test]
fn unknown_target_report_refuses_naming_the_word() {
    assert_eq!(
        unknown_target_report("no-such-branch"),
        Report {
            verb: "evidence".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["\"no-such-branch\" names no commit in this repository; nothing was read or recorded".to_string()],
            owner: None,
            next: "name a commit git can resolve (its object ID, or a branch) or a squash's change ID, then repeat"
                .to_string(),
            fields: Vec::new(),
        }
    );
}

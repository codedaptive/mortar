//! unknown_target_report: the refusal of `ccwuji evidence` when its commit word names no commit.

use crate::report::{ExitCode, Report};

/// Exit 3, outcome "refused", naming the word; no owner, no fields. Git resolves the word only once the line is read,
/// so this is a refusal, not a usage error.
pub fn unknown_target_report(word: &str) -> Report {
    Report {
        verb: "evidence".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{word:?} names no commit in this repository; nothing was read or recorded")],
        owner: None,
        next: "name a commit git can resolve (its object ID, or a branch) or a squash's change ID, then repeat"
            .to_string(),
        fields: Vec::new(),
    }
}

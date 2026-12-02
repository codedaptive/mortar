//! Reports for a failed install whose record was written: every recovery names `ccwuji uninstall` (SPEC-cli 07).

use std::path::PathBuf;
use crate::report::{ExitCode, Report};
use super::{apply_failure, RecordItem};

#[test]
fn empty_record_says_nothing_was_applied() {
    assert_eq!(apply_failure("disk failed", &[]), Report {
        verb: "install".into(), exit: ExitCode::Failure, outcome: "failed".into(),
        lines: vec!["disk failed".into(), "no step was applied and no folder was made".into()],
        owner: None, next: "repeat the same command".into(), fields: vec![],
    });
}

#[test]
fn recorded_items_are_named_in_order() {
    let items = [
        RecordItem::File { path: PathBuf::from("/h/bin/ccwuji"), hash: "hash".into() },
        RecordItem::Dir { path: PathBuf::from("/h/bin") },
    ];
    assert_eq!(apply_failure("disk failed", &items), Report {
        verb: "install".into(), exit: ExitCode::Failure, outcome: "failed".into(),
        lines: vec!["disk failed".into(),
            "recorded, so ccwuji uninstall can remove it: /h/bin/ccwuji".into(),
            "recorded, so ccwuji uninstall can remove it: /h/bin".into()],
        owner: None, next: "once the failure above is fixed, repeat the same command to finish the install, or run ccwuji uninstall to remove what was placed".into(), fields: vec![],
    });
}

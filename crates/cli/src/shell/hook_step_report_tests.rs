//! hook_step_report: a hook step stopped by git or the disk is a failure (exit 5) under the verb that ran the move,
//! in the guard's own words. The errors are built as data.

use std::path::PathBuf;

use gitio::GitError;
use land::GuardError;

use super::hook_step_report;
use crate::report::{ExitCode, Report};

fn failed(lines: &[&str]) -> Report {
    Report {
        verb: "status".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn a_stopped_hook_step_is_reported_under_the_verb_that_ran_it() {
    let rows = [
        (
            GuardError::Git(GitError {
                args: vec!["rev-parse".to_string(), "--git-path".to_string(), "hooks".to_string()],
                code: Some(128),
                stderr: "fatal: not a git repository".to_string(),
            }),
            failed(&["git could not name the repository's hooks folder or common dir"]),
        ),
        (
            GuardError::Io { path: PathBuf::from("/r/.git/hooks/pre-push"), error: std::io::Error::other("disk full") },
            failed(&[
                "reading or writing /r/.git/hooks/pre-push failed: disk full",
                "what was already written is the guard's own and harmless; a repeat writes only what is missing or \
                 different",
            ]),
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(hook_step_report("status", &error), expected, "{error:?}");
    }
}

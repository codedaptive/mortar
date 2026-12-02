//! common_dir_refusal: git refusing with an exit code (read as no repository) skips the move; git with no exit code (it
//! did not run, or the common dir could not be resolved) is a failure (exit 5) naming git's error.

use std::path::Path;

use gitio::GitError;

use super::common_dir_refusal;
use crate::report::{ExitCode, Report};

#[test]
fn only_git_without_an_exit_code_stops_the_verb() {
    let rows = [
        (
            GitError {
                args: vec!["rev-parse".to_string(), "--git-common-dir".to_string()],
                code: Some(128),
                stderr: "fatal: not a git repository\n".to_string(),
            },
            None,
        ),
        (
            GitError {
                args: Vec::new(),
                code: None,
                stderr: "cannot resolve \"/r/.git\": No such file or directory".to_string(),
            },
            Some(Report {
                verb: "log".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["git: no exit code: cannot resolve \"/r/.git\": No such file or directory".to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            }),
        ),
    ];
    for (error, expected) in rows {
        let label = format!("{error:?}");
        assert_eq!(common_dir_refusal("log", Path::new("/r"), error), expected, "{label}");
    }
}

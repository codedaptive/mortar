//! The report of a verb stopped by the git floor check: `Git::version` failed before the verb ran.
//!
//! The check runs for every verb but the exempt ones, so no exempt verb gets this report: help and `--version` never
//! reach run; install and uninstall set up the harness (checks_git_floor says why no git version stops them);
//! guard-hook runs on every ref update, where an extra `git version` process would cost every update.
//!
//! An error with an exit code or args is a failure report. One with neither is a refusal: gitio's Unavailable (the
//! error `GitError::is_unavailable` answers true for), a git below the floor, a git killed by a signal, or `git
//! version` output gitio cannot read. Unavailable means git could not be run: no `git` on an absolute PATH entry (so
//! none with PATH unset or empty), one that did not start, or one that did not answer in time. The error cannot tell
//! those apart, so each gets SPEC-cli 01's could-not-be-run refusal, naming all three.

use gitio::{GitError, Version};

use crate::report::{failure_report, ExitCode, Report};

/// Three answers. An error with args or an exit code is a failure report of the error. gitio's Unavailable
/// (`error.is_unavailable()`) is Refused (exit 3), outcome "refused", saying git could not be run because Wuji runs
/// only the first git on an absolute PATH entry and none was there, or it did not start or did not answer in time;
/// next, put a working git at gitio's floor (`Version::FLOOR`, as major.minor) or newer first among PATH's absolute
/// entries, then run `ccwuji <command>` again. Any other error with neither (a git below the floor, a git killed by a
/// signal, or `git version` output gitio cannot read) is Refused with gitio's stderr as the one line; next, install
/// git at the floor or newer, then run `ccwuji <command>` again. `verb` is the report's verb; `command` is the command
/// run, with its sub-verb for folder and guard (floor_command), since `ccwuji guard` alone is not a step anyone can run.
pub(crate) fn git_floor_report(verb: &str, command: &str, error: &GitError) -> Report {
    if !error.args.is_empty() || error.code.is_some() {
        return failure_report(verb, &error.to_string());
    }
    let floor = format!("{}.{}", Version::FLOOR.major, Version::FLOOR.minor);
    let (line, next) = if error.is_unavailable() {
        (
            "git could not be run: Wuji runs only the first git on an absolute PATH entry, and none was there, or it \
             did not start or did not answer in time"
                .to_string(),
            format!(
                "put a working git {floor} or newer first among PATH's absolute entries, then run ccwuji {command} again"
            ),
        )
    } else {
        (error.stderr.clone(), format!("install git {floor} or newer, then run ccwuji {command} again"))
    };
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line],
        owner: Some("this machine's git".to_string()),
        next,
        fields: Vec::new(),
    }
}

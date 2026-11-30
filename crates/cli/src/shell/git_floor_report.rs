//! The report of a verb stopped by the git floor check: `Git::version` failed before the verb ran.
//!
//! The check runs for every verb but the exempt ones, so no exempt verb gets this report: help and `--version` never
//! reach run; install and uninstall set up the harness (checks_git_floor says why no git version stops them);
//! guard-hook runs on every ref update, where an extra `git version` process would cost every update.
//!
//! An error with an exit code or args is a failure report. One with neither is a refusal: gitio's Unavailable, a git
//! killed by a signal, or `git version` output gitio cannot read. Unavailable means git could not be run or was stopped
//! before it answered: no `git` on an absolute PATH entry (so none with PATH unset or empty), one that would not
//! spawn, or one stopped by its bounded limit. The error cannot tell those apart, so each gets SPEC-cli 01's no-git
//! refusal.

use gitio::{GitError, Version};

use crate::report::{failure_report, ExitCode, Report};

/// The stderr gitio gives ccvcslib's Unavailable (git could not be run, or was stopped before it answered), with no
/// args and no code (gitio's git_error_from_vcs_error.rs, "Unavailable has no code and a fixed stderr"). gitio
/// exports no predicate for it, so this text tells it apart.
const NO_GIT_STDERR: &str = "git could not be run";

/// Three answers. An error with args or an exit code is a failure report of the error. gitio's Unavailable (no git
/// on an absolute PATH entry, one that would not spawn, or one stopped by its bounded limit) is Refused (exit 3),
/// outcome "refused", saying no git could be run from an absolute PATH entry; next, install git at gitio's floor
/// (`Version::FLOOR`, as major.minor) or newer, or put its folder on PATH as an absolute path. Any other error with
/// neither (a git below the floor, a git killed by a signal, or `git version` output gitio cannot read) is Refused
/// with gitio's stderr as the one line; next, install git at the floor or newer.
pub(crate) fn git_floor_report(verb: &str, error: &GitError) -> Report {
    if !error.args.is_empty() || error.code.is_some() {
        return failure_report(verb, &error.to_string());
    }
    let floor = format!("{}.{}", Version::FLOOR.major, Version::FLOOR.minor);
    let (line, next) = if error.stderr == NO_GIT_STDERR {
        (
            "no git could be run from an absolute PATH entry".to_string(),
            format!(
                "install git {floor} or newer, or put the folder that holds it on PATH as an absolute path, then repeat the command"
            ),
        )
    } else {
        (error.stderr.clone(), format!("install git {floor} or newer, then repeat the command"))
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

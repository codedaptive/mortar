use gitio::{GitError, Version};

use super::git_floor_report;
use crate::report::{self, ExitCode, Report};

#[test]
fn below_floor_is_refused_with_the_found_version_and_install_step() {
    assert_eq!(
        Version::FLOOR,
        Version { major: 2, minor: 46, patch: 0 },
        "a floor move means updating this report pin"
    );
    let error = Version { major: 2, minor: 39, patch: 5 }.require_floor().unwrap_err();
    assert_eq!(
        git_floor_report("status", "status", &error),
        Report {
            verb: "status".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![error.stderr.clone()],
            owner: Some("this machine's git".to_string()),
            next: "install git 2.46 or newer, then run mr status again".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn unreadable_version_output_is_refused_with_the_below_floor_install_step() {
    let error = Version::parse(b"not git at all").unwrap_err();
    let below_floor = Version { major: 2, minor: 39, patch: 5 }.require_floor().unwrap_err();
    assert_eq!(
        git_floor_report("join", "join", &error),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![error.stderr.clone()],
            owner: Some("this machine's git".to_string()),
            next: git_floor_report("join", "join", &below_floor).next,
            fields: Vec::new(),
        }
    );
}

#[test]
fn below_floor_next_step_names_floor_without_patch() {
    let floor = Version::FLOOR;
    let error = Version { major: 2, minor: 39, patch: 5 }.require_floor().unwrap_err();
    let next = git_floor_report("status", "status", &error).next;
    // The report pin carries today's value; this ties the text to FLOOR if the floor moves but the code does not.
    assert!(next.contains(&format!("git {}.{} or newer", floor.major, floor.minor)));
    assert!(!next.contains(&format!("{}.{}.{}", floor.major, floor.minor, floor.patch)));
}

#[test]
fn git_that_could_not_be_run_is_refused_with_the_working_git_first_step() {
    // gitio's GitError for ccvcslib's Unavailable: no args, no code, its fixed stderr.
    let error = GitError { args: Vec::new(), code: None, stderr: "git could not be run".to_string() };
    assert_eq!(
        git_floor_report("guard", "guard install", &error),
        Report {
            verb: "guard".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "git could not be run: Mortar runs only the first git on an absolute PATH entry, and none was there, \
                 or it did not start or did not answer in time"
                    .to_string()
            ],
            owner: Some("this machine's git".to_string()),
            next: "put a working git 2.46 or newer first among PATH's absolute entries, then run mr guard install again"
                .to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn git_version_spawn_failure_is_a_failure_report() {
    let error = GitError {
        args: vec!["version".to_string()],
        code: None,
        stderr: "could not run git: No such file or directory (os error 2)".to_string(),
    };
    assert_eq!(git_floor_report("status", "status", &error), report::failure_report("status", &error.to_string()));
}

#[test]
fn nonzero_git_version_is_a_failure_report() {
    let error = GitError {
        args: vec!["version".to_string()],
        code: Some(1),
        stderr: "git version failed".to_string(),
    };
    assert_eq!(git_floor_report("join", "join", &error), report::failure_report("join", &error.to_string()));
}

#[test]
fn below_floor_next_names_the_sub_verb_the_command_was_run_with() {
    let error = Version { major: 2, minor: 39, patch: 5 }.require_floor().unwrap_err();
    let report = git_floor_report("folder", "folder request", &error);
    assert_eq!(report.verb, "folder");
    assert_eq!(report.next, "install git 2.46 or newer, then run mr folder request again");
}

//! bisect on throwaway repositories: five landings after a passing L0, the third breaks check.sh.
//! Each case checks bisect's answer and that no probe worktree, git bisect ref or BISECT_* file is left behind.
//! A probe that times out waits out the real time limit, so that case is in the validation target.
//! The two culprit cases are unix only: their probes run check.sh through /bin/sh, which Windows lacks. The refusal
//! and cannot-start cases run everywhere.

#[path = "bisect_zit/history.rs"]
mod history;
#[path = "bisect_zit/steps.rs"]
mod steps;

use gitio::Git;
use history::{build, off_main, Third};
use land::{bisect, BisectError, TestCommand};
use steps::{assert_clean, bisect_in, check_script, refs, LIMIT};
// Windows lacks /bin/sh, so the culprit cases that use these do not build there.
#[cfg(unix)]
use {
    history::IDS,
    land::{BisectAnswer, Culprit},
    oplog::ChangeId,
    steps::assert_probes_removed,
};

// Windows lacks /bin/sh, which check_script runs.
#[cfg(unix)]
#[test]
fn bisect_names_the_merge_landing_that_broke_the_script() {
    let history = build(Third::Merge("exit 1\n"), None);
    let report = bisect_in(&history, 0, &check_script()).unwrap();
    let expected = Culprit {
        commit: history.landings[3].clone(),
        change_id: Some(ChangeId::parse(IDS[2]).unwrap()),
        zone: Some("zone-three".into()),
    };
    assert_eq!(report.answer, BisectAnswer::Culprit(expected));
    assert_probes_removed(&history, &report);
}

#[test]
fn a_command_that_cannot_start_stops_the_search() {
    let history = build(Third::Merge("exit 1\n"), None);
    let command = TestCommand { program: "/nonexistent/mortar-no-such-program".into(), args: vec![] };
    let result = bisect_in(&history, 0, &command);
    let Err(BisectError::ProbeCouldNotRun { commit, .. }) = &result else {
        panic!("not ProbeCouldNotRun: {result:?}")
    };
    assert_eq!(*commit, history.landings[5]);
    assert_clean(&history);
}

#[test]
fn a_last_pass_off_the_first_parent_line_is_refused() {
    let history = build(Third::Merge("exit 1\n"), None);
    let squash = history.squash.clone().unwrap();
    let git = Git::new(&history.repo.path);
    let result = bisect(&git, &refs(), &squash, &history.landings[5], &check_script(), LIMIT);
    let Err(BisectError::OffTheLine { last_pass, failed }) = &result else { panic!("not OffTheLine: {result:?}") };
    assert_eq!((last_pass, failed), (&squash, &history.landings[5]));
    assert_clean(&history);
}

#[test]
fn a_failed_commit_off_origin_is_refused() {
    let history = build(Third::Merge("exit 1\n"), None);
    let side = off_main(&history);
    let git = Git::new(&history.repo.path);
    let result = bisect(&git, &refs(), &history.landings[0], &side, &check_script(), LIMIT);
    let Err(BisectError::NotOnOrigin { failed, origin_branch }) = &result else {
        panic!("not NotOnOrigin: {result:?}")
    };
    assert_eq!((failed, origin_branch.as_str()), (&side, "main"));
    assert_clean(&history);
}

// Windows lacks /bin/sh, which check_script runs.
#[cfg(unix)]
#[test]
fn a_landing_without_trailers_is_still_named() {
    let history = build(Third::PlainFastForward("exit 1\n"), None);
    let report = bisect_in(&history, 0, &check_script()).unwrap();
    let expected = Culprit { commit: history.landings[3].clone(), change_id: None, zone: None };
    assert_eq!(report.answer, BisectAnswer::Culprit(expected));
    assert!(report.to_string().contains("carries no squash trailers"), "{report}");
    assert_probes_removed(&history, &report);
}

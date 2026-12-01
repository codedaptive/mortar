//! The validation group: land's tests that wait on a real clock, here bisect with a probe that runs out its time limit.
//! Unix only: the probe runs check.sh through /bin/sh, which Windows lacks.
#![cfg(unix)]

// The history also serves the bisect_zit cases; this target builds only a merge landing and reads no squash.
#[allow(dead_code)]
#[path = "../bisect_zit/history.rs"]
mod history;
#[path = "../bisect_zit/steps.rs"]
mod steps;

use history::{build, Third};
use land::{BisectAnswer, ProbeOutcome};
use steps::{assert_probes_removed, bisect_in, check_script, LIMIT};

#[test]
fn a_timed_out_probe_counts_as_a_fail() {
    let history = build(Third::Merge("exec sleep 600\n"), Some("exit 1\n"));
    let report = bisect_in(&history, 0, &check_script()).unwrap();
    let BisectAnswer::Culprit(culprit) = &report.answer else { panic!("no culprit: {report}") };
    assert_eq!(culprit.commit, history.landings[3]);
    let timed_out: Vec<_> =
        report.probes.iter().filter(|probe| matches!(probe.outcome, ProbeOutcome::TimedOut { .. })).collect();
    assert_eq!(timed_out.len(), 1, "{report}");
    assert_eq!(timed_out[0].outcome, ProbeOutcome::TimedOut { limit: LIMIT });
    assert_eq!(timed_out[0].commit, history.landings[3]);
    assert!(report.to_string().contains("timed out"), "{report}");
    assert_probes_removed(&history, &report);
}

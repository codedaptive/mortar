//! refs_outcome_report: no old refs, done and repeated let the verb run; failed stops it with a failure (exit 5).

use oplog::{ApplyOutcome, OpPhase, OpRecord};

use super::refs_outcome_report;
use crate::report::{ExitCode, Report};

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-1".to_string(),
        key: "rename-refs".to_string(),
        kind: "rename-refs".to_string(),
        actor: "ccwuji".to_string(),
        reason: String::new(),
        at: 1_763_100_000,
        phase,
        moves: Vec::new(),
        result: None,
    }
}

#[test]
fn only_a_failed_refs_move_stops_the_verb() {
    let failed = Report {
        verb: "log".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec!["a ref under refs/mortar or refs/mortar-backup moved while the rename's move ran; nothing moved"
            .to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    };
    let rows = [
        (None, None),
        (Some(ApplyOutcome::Done(record(OpPhase::Done))), None),
        (Some(ApplyOutcome::Repeated(record(OpPhase::Done))), None),
        (Some(ApplyOutcome::Failed(record(OpPhase::Failed))), Some(failed)),
    ];
    for (outcome, expected) in rows {
        assert_eq!(refs_outcome_report("log", &outcome), expected, "{outcome:?}");
    }
}

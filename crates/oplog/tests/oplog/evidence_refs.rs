//! Joins undo and restore (planning from the real op log and real ref reads) with their refusal of a planned move
//! of an evidence record under refs/wuji/evidence/: refused as EvidenceRecord naming the ref, whatever the undone
//! op's kind, with the op log bytes and the refs unchanged; a ref under refs/wuji/evidencex/ is not one.

use crate::support::{caller, refs, test_op, Fixture};
use oplog::{apply, oplog_path, restore, undo, ApplyOutcome, OplogError, RefMove};
use std::fs;

const EVIDENCE: &str = "refs/wuji/evidence/c1/approval";
const REFUSAL: &str = "refs/wuji/evidence/c1/approval is an evidence record, which is never moved";

#[test]
fn undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind() {
    for kind in ["join", "evidence-record", "evidence-fetched"] {
        let f = Fixture::new();
        let mut created = test_op("created", "original-agent", vec![create(EVIDENCE, &f)]);
        created.kind = kind.into();
        apply(&f.git, &f.common, &created).unwrap();
        let log = fs::read(oplog_path(&f.common)).unwrap();
        let before = refs(&f);
        let refused = undo(&f.git, &f.common, &[EVIDENCE.into()], &caller("evidence-undo"), &[]);
        assert_evidence_refusal(refused, &format!("undo of a {kind} op"));
        assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), log, "{kind}: a refused undo wrote to the op log");
        assert_eq!(refs(&f), before, "{kind}: a refused undo moved refs");
    }
}

#[test]
fn undo_of_a_create_under_evidencex_is_not_refused() {
    let f = Fixture::new();
    let lookalike = "refs/wuji/evidencex/a";
    apply(&f.git, &f.common, &test_op("created", "original-agent", vec![create(lookalike, &f)])).unwrap();
    let undone = undo(&f.git, &f.common, &[lookalike.into()], &caller("lookalike-undo"), &[]);
    assert!(matches!(undone, Ok(ApplyOutcome::Done(_))), "{undone:?}");
    assert_eq!(f.git.read_ref(lookalike).unwrap(), None, "the undo did not delete {lookalike}");
}

#[test]
fn restore_refuses_to_delete_an_evidence_ref_created_after_the_checkpoint() {
    let f = Fixture::new();
    let checkpoint = test_op("checkpoint", "original-agent", vec![RefMove {
        refname: "refs/wuji/a".into(),
        old: Some(f.objects[0].clone()),
        new: f.objects[1].clone(),
    }]);
    apply(&f.git, &f.common, &checkpoint).unwrap();
    apply(&f.git, &f.common, &test_op("created", "original-agent", vec![create(EVIDENCE, &f)])).unwrap();
    let log = fs::read(oplog_path(&f.common)).unwrap();
    let before = refs(&f);
    let refused = restore(&f.git, &f.common, "checkpoint", &[EVIDENCE.into()], &caller("evidence-restore"), &[]);
    assert_evidence_refusal(refused, "restore");
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), log, "a refused restore wrote to the op log");
    assert_eq!(refs(&f), before, "a refused restore moved refs");
}

fn create(name: &str, f: &Fixture) -> RefMove {
    RefMove { refname: name.into(), old: None, new: f.objects[1].clone() }
}

fn assert_evidence_refusal(result: Result<ApplyOutcome, OplogError>, row: &str) {
    let error = result.expect_err(row);
    assert_eq!(error.to_string(), REFUSAL, "{row}");
    match error {
        OplogError::EvidenceRecord { refname } => assert_eq!(refname, EVIDENCE, "{row}"),
        other => panic!("{row}: expected EvidenceRecord naming {EVIDENCE}: {other:?}"),
    }
}

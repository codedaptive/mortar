//! source(): the wrapped error for Git and Oplog; none for the refusals record_evidence makes itself (BadName,
//! BadDetail).

use super::EvidenceError;
use gitio::GitError;
use oplog::OplogError;
use std::error::Error;

fn git_error() -> GitError {
    GitError { args: vec!["cat-file".to_string()], code: Some(128), stderr: "bad object".to_string() }
}

#[test]
fn git_source_is_the_inner_git_error() {
    let error = EvidenceError::Git(git_error());
    assert_eq!(error.source().and_then(|s| s.downcast_ref::<GitError>()), Some(&git_error()));
}

#[test]
fn oplog_source_is_the_inner_oplog_error() {
    let error = EvidenceError::Oplog(OplogError::UnknownOp { op_id: "op-3".to_string() });
    let op_id = error.source().and_then(|s| s.downcast_ref::<OplogError>()).map(|e| match e {
        OplogError::UnknownOp { op_id } => op_id.as_str(),
        _ => "another variant",
    });
    assert_eq!(op_id, Some("op-3"));
}

#[test]
fn refusals_record_evidence_makes_itself_have_no_source() {
    let refusals = [
        EvidenceError::BadName { name: "Approval".to_string() },
        EvidenceError::BadDetail { detail: "a\nb".to_string() },
    ];
    for refusal in &refusals {
        assert!(refusal.source().is_none(), "{refusal:?}");
    }
}

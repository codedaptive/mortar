//! EvidenceTarget: the commit an evidence line names, as its word was read.
//! A bare type; parse_evidence_args_tests builds it.

use oplog::ChangeId;

/// A change ID, resolved to its squash's commit through `refs/wuji/squash/*` as would-merge resolves one; or any other
/// word, resolved by git to the commit it names (it need not be a squash: an integration commit is one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceTarget {
    Change(ChangeId),
    Rev(String),
}

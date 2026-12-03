//! EvidenceGap: one name the rule asks for that a commit does not carry. A bare type; tests/evidence_zit
//! (recording.rs) exercises it through missing_evidence.

use gitio::Oid;

/// `commit` carries no readable record named `name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceGap {
    pub commit: Oid,
    pub name: String,
}

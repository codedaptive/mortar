//! EvidenceStage: which of the rule's lists a check reads. A bare type; tests/evidence_zit (recording.rs) exercises
//! it through missing_evidence.

/// Land: the rule's `land` names. Publish: its `publish` names.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EvidenceStage {
    Land,
    Publish,
}

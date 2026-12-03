//! RecordEvidenceAnswer: what record_evidence did. A bare type; tests/evidence_zit (recording.rs) exercises each
//! variant.

use crate::evidence::EvidenceEntry;

/// Recorded: the ref `refname` was created. AlreadyRecorded: it already held a record with the same detail and the
/// same attachment bytes; nothing was written. Differs: it holds `standing`, which is not that record (another detail,
/// other bytes, or unreadable); nothing was moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordEvidenceAnswer {
    Recorded { refname: String },
    AlreadyRecorded { refname: String },
    Differs { refname: String, standing: EvidenceEntry },
}

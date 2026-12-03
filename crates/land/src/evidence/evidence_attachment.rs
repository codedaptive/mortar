//! EvidenceAttachment: the record's `file` field. A bare type; encode_evidence_record_tests and
//! decode_evidence_record_tests exercise it.

/// The attached file's name and its size in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceAttachment {
    pub name: String,
    pub size: u64,
}

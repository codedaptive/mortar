//! EvidenceFile: a file to attach to an evidence record. A bare type; tests/evidence_zit (recording.rs) exercises it
//! through record_evidence.

/// The file's name, kept in the record's `file` field, and its bytes, stored as the record tree's `attachment`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

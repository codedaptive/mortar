//! EvidenceRecord: one piece of evidence for one commit, as evidence.json holds it. A bare type;
//! encode_evidence_record_tests and decode_evidence_record_tests exercise it.

use crate::evidence::EvidenceAttachment;
use gitio::Oid;

/// `name` holds for `commit`, whose tree is `tree`: recorded by `actor` at `time` (UTC, RFC 3339), with `detail` (one
/// line, may be empty) and the attached file's name and size, or None when no file was attached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRecord {
    pub name: String,
    pub commit: Oid,
    pub tree: Oid,
    pub actor: String,
    pub time: String,
    pub detail: String,
    pub file: Option<EvidenceAttachment>,
}

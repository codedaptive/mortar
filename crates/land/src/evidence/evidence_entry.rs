//! EvidenceEntry: what one ref under `refs/wuji/evidence/<commit>/` holds. A bare type; missing_names_tests exercises
//! both variants, and tests/evidence_zit (recording.rs) reads each from a real repository.

use crate::evidence::EvidenceRecord;

/// Record: a readable record bound to the commit and its tree. Unreadable: the ref's last part `name`, the full
/// `refname` and `why` it is not evidence (its objects are gone, its evidence.json cannot be parsed, or it names
/// another commit, tree or name); it counts as missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceEntry {
    Record(EvidenceRecord),
    Unreadable { name: String, refname: String, why: String },
}

//! EvidenceWords: the words of `ccwuji evidence` once read, by sub-verb.
//! A bare type; parse_evidence_args_tests builds it.

use super::{EvidenceAddWords, EvidenceTarget};

/// `add`'s words, or the commit `list` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceWords {
    Add(EvidenceAddWords),
    List(EvidenceTarget),
}

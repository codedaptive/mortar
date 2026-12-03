//! EvidenceAddWords: the words of `ccwuji evidence add` once read.
//! A bare type; parse_evidence_args_tests builds it.

use super::EvidenceTarget;

/// The evidence `name`, the commit it holds for, `--detail`'s text and `--file`'s path, each None when not given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceAddWords {
    pub name: String,
    pub target: EvidenceTarget,
    pub detail: Option<String>,
    pub file: Option<String>,
}

//! evidence_sub_verb: which of evidence's sub-verbs a `ccwuji evidence` line names. parse_args reads it before the
//! line goes further, so a missing or unknown sub-verb is a usage error before the git floor (SPEC-cli 01, Folder
//! context); parse_evidence_args reads it again with the words after it.

use super::EvidenceSub;

/// The sub-verb `rest`'s first word names, add or list. The Err is the reason: no first word, or, naming it, a word
/// that is no sub-verb of evidence. The words after it are parse_evidence_args' to read.
pub fn evidence_sub_verb(rest: &[String]) -> Result<EvidenceSub, String> {
    match rest.first().map(String::as_str) {
        None => Err("evidence needs a sub-verb: add or list".to_string()),
        Some("add") => Ok(EvidenceSub::Add),
        Some("list") => Ok(EvidenceSub::List),
        Some(other) => Err(format!("unknown evidence sub-verb {other:?}")),
    }
}

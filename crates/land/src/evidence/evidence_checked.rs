//! EvidenceChecked: the answer of an entry point that checks the evidence rule before it acts. A bare type with no
//! test of its own: it holds what the checking entry point answers, and that entry point's tests exercise it.

use gitio::Oid;

/// Done: the rule held and the entry point acted, answering `T`. NoRule: the config has no `evidence` key, so nothing
/// was done. EvidenceMissing: `commit` lacks `names` (in rule order), so nothing was done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceChecked<T> {
    Done(T),
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
}

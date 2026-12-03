//! first_evidence_gap: the commit a refusal for missing evidence names, from missing_evidence's gaps.
//! first_evidence_gap_tests covers it.

use crate::evidence::EvidenceGap;
use gitio::Oid;

/// None when `gaps` is empty. Otherwise the first gap's commit, with the names of every gap for that commit in the
/// order given (missing_evidence gives rule order); gaps for other commits are left out.
pub(crate) fn first_evidence_gap(gaps: Vec<EvidenceGap>) -> Option<(Oid, Vec<String>)> {
    let commit = gaps.first()?.commit.clone();
    let names = gaps.into_iter().filter(|gap| gap.commit == commit).map(|gap| gap.name).collect();
    Some((commit, names))
}

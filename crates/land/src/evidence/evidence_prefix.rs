//! evidence_prefix: the ref prefix every evidence record of one commit lives under. evidence_prefix_tests covers it.

use gitio::Oid;

/// `refs/wuji/evidence/<commit>/`, with the trailing slash, so it lists only that commit's records.
pub fn evidence_prefix(commit: &Oid) -> String {
    format!("refs/wuji/evidence/{commit}/")
}

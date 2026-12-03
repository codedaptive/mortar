//! evidence_refname: the ref one evidence record lives at. evidence_refname_tests covers it.

use crate::evidence::evidence_prefix;
use gitio::Oid;

/// `refs/wuji/evidence/<commit>/<name>`.
pub fn evidence_refname(commit: &Oid, name: &str) -> String {
    format!("{}{name}", evidence_prefix(commit))
}

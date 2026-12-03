//! is_zero: whether git wrote the all-zero oid. No sibling unit test: guard_decide_tests covers it through
//! guard_decide (zero old and new, sha1 and sha256), and guard_decide_with_evidence_tests through
//! guard_decide_with_evidence.

use gitio::Oid;

/// Whether git wrote the all-zero oid: no ref on that side.
pub(crate) fn is_zero(oid: &Oid) -> bool {
    oid.as_str().bytes().all(|b| b == b'0')
}

//! GUARD_OWNER: who may move a guarded ref, as every guard refusal names it. A const only; guard_decide_tests and
//! guard_decide_with_evidence_tests assert it on each refusal.

/// The landing surface, the only place origin, integration and the evidence refs are moved from.
pub(crate) const GUARD_OWNER: &str = "the landing surface: ccwuji land and ccwuji publish";

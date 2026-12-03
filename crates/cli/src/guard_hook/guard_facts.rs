//! GuardFacts: what `ccwuji guard-hook` reads from the repository for land::guard_decide_with_evidence when the
//! verdict can depend on it. A bare type; decide_with_intent_tests exercises it.

use land::{EvidenceRule, OriginEvidence};
use oplog::RefMove;

/// `moves`: the open intent's moves WUJI_OP names (None when it is unset or names no open intent). `rule`: the
/// config's evidence rule (None when the config has none, or there is no config). `evidence`: what
/// land::read_guard_evidence read for the input's origin branch lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFacts {
    pub moves: Option<Vec<RefMove>>,
    pub rule: Option<EvidenceRule>,
    pub evidence: Vec<OriginEvidence>,
}

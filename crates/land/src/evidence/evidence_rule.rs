//! EvidenceRule: the repository's evidence rule, the config's `evidence` key. A bare type; tests/evidence_zit
//! (recording.rs) exercises it through missing_evidence.

/// The names each squash commit must carry before it lands (`land`), and the names the integration commit publish
/// would push must carry (`publish`). Both empty is the operator's choice to require nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRule {
    pub land: Vec<String>,
    pub publish: Vec<String>,
}

//! The config's evidence rule (SPEC-land 10 "The rule").
//! A bare type; decode_evidence_tests, decode_config_tests and encode_config_tests exercise it.

/// The evidence names that must be recorded before land (`land`) and before publish (`publish`). Both empty
/// means the operator requires none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceRule {
    pub land: Vec<String>,
    pub publish: Vec<String>,
}

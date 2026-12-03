//! with_no_evidence_required: a land, publish or `ccwuji guard status` answer saying the repository's rule requires
//! no evidence, when the operator chose that (SPEC-land 10 "The rule").

use land::EvidenceRule;

use super::NO_EVIDENCE_REQUIRED;
use crate::report::Report;

/// A rule with both lists empty appends NO_EVIDENCE_REQUIRED as the last of `report.lines`, so a missing rule is
/// never taken for one that requires nothing; any other rule, or none, returns the report unchanged.
pub(crate) fn with_no_evidence_required(mut report: Report, rule: Option<&EvidenceRule>) -> Report {
    if rule.is_some_and(|rule| rule.land.is_empty() && rule.publish.is_empty()) {
        report.lines.push(NO_EVIDENCE_REQUIRED.to_string());
    }
    report
}

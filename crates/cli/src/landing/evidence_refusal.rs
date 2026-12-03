//! EvidenceRefusal: why land's evidence-checked entries refused a landing or a publish, as the cli reports it.
//! A bare type; evidence_refusal_report_tests exercises each variant.

use gitio::Oid;

/// The refusals land_batch_checked (EvidenceChecked) and publish_with_push_checked (CheckedPublish) give besides
/// Done. NoRule: the config has no `evidence` key. EvidenceMissing: `commit` lacks `names`, in the rule's order.
/// OriginUnevidenced (publish only): someone else moved the remote's origin branch to `found`, which lacks the
/// rule's `publish` names `names`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EvidenceRefusal {
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
    OriginUnevidenced { found: Oid, names: Vec<String> },
}

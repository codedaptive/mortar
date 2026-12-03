//! publish_with_push_checked: publish_with_push under the repository's evidence rule (SPEC-land 10, "Where it is
//! checked"). It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_with_gate and missing_evidence, which run git; first_evidence_gap_tests
//! covers the refusal it builds. Covered by the publish_zit tests (evidence.rs, through publish_checked)
//! publish_checked_refuses_a_tip_without_ccjin_proven, publish_checked_refuses_a_member_without_approval,
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them,
//! a_moved_remote_with_its_evidence_is_taken_in_with_its_records and
//! a_moved_remote_without_its_evidence_is_not_taken_in.

use crate::evidence::{missing_evidence, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, publish_with_gate, CheckedPublish, PublishError, PublishGate, PublishOutcome};
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use std::ops::ControlFlow;
use std::slice::from_ref;

/// No rule (the config has no `evidence` key): NoRule, with nothing read or written. Otherwise publish_with_gate,
/// whose gate checks with missing_evidence:
/// - before the landing is published (the push; with push off, step 2): the rule's `publish` names on the batch tip
///   (the newest member's integration), then its `land` names on each member's squash in landing order. The first
///   commit lacking any is EvidenceMissing { commit, names in rule order }: nothing pushed, nothing moved, no push
///   intent opened. A repeat whose push already landed is not checked again.
/// - after a remote someone else moved is fetched to F with its evidence refs: the rule's `publish` names on F. Any
///   missing is OriginUnevidenced { found: F, names }: the local origin is not moved and nothing is backed out, so
///   the landing stays in flight.
///
/// Otherwise Done with publish_with_push's outcome. A git failure reading the evidence is Git.
pub fn publish_with_push_checked(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    push: bool,
    rule: Option<&EvidenceRule>,
) -> Result<CheckedPublish<PublishOutcome>, PublishError> {
    let Some(rule) = rule else {
        return Ok(CheckedPublish::NoRule);
    };
    let missing =
        |stage: EvidenceStage, commits: &[Oid]| missing_evidence(git, rule, stage, commits).map_err(PublishError::Git);
    let gate = |at: PublishGate<'_>| -> Result<ControlFlow<CheckedPublish<PublishOutcome>>, PublishError> {
        Ok(match at {
            PublishGate::Publish { state } => {
                let mut gaps = missing(EvidenceStage::Publish, from_ref(&state.newest.integration))?;
                let squashes: Vec<Oid> = state.members().map(|member| member.squash.clone()).collect();
                gaps.extend(missing(EvidenceStage::Land, &squashes)?);
                match first_evidence_gap(gaps) {
                    Some((commit, names)) => ControlFlow::Break(CheckedPublish::EvidenceMissing { commit, names }),
                    None => ControlFlow::Continue(()),
                }
            }
            PublishGate::Fetched { found } => {
                let gaps = missing(EvidenceStage::Publish, from_ref(found))?;
                match first_evidence_gap(gaps) {
                    Some((found, names)) => ControlFlow::Break(CheckedPublish::OriginUnevidenced { found, names }),
                    None => ControlFlow::Continue(()),
                }
            }
        })
    };
    Ok(publish_with_gate(git, refs, actor, push, gate)?.map_or_else(|refused| refused, CheckedPublish::Done))
}

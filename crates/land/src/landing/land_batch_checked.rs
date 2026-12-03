//! land_batch_checked: land_batch under the repository's evidence rule (SPEC-land 10, "Where it is checked").
//! No unit test: it answers through land_batch_with and missing_evidence, which run git; first_evidence_gap_tests
//! covers the refusal it builds. Covered by the landing_zit tests (evidence.rs)
//! land_batch_checked_refuses_a_squash_without_approval_and_lands_it_with_approval and
//! land_batch_checked_with_no_rule_or_an_empty_rule.

use crate::evidence::{missing_evidence, EvidenceChecked, EvidenceRule, EvidenceStage};
use crate::landing::{first_evidence_gap, land_batch_with, BatchLandAnswer, LandError};
use crate::squash::{LandRefs, Squash};
use gitio::{Git, Oid};
use std::ops::ControlFlow;

/// No rule (the config has no `evidence` key): NoRule, with nothing read or written. Otherwise land_batch_with, whose
/// gate (run for a new landing only, after Repeat, Resume and Busy are decided and before anything is written) asks
/// missing_evidence for the rule's `land` names on the squash commit: any missing is EvidenceMissing { commit: the
/// squash commit, names in rule order }, with nothing written; else Done with land_batch's answer. A git failure
/// reading the evidence is Git.
pub fn land_batch_checked(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    rule: Option<&EvidenceRule>,
) -> Result<EvidenceChecked<BatchLandAnswer>, LandError> {
    let Some(rule) = rule else {
        return Ok(EvidenceChecked::NoRule);
    };
    let gate = |commit: &Oid| {
        let gaps = missing_evidence(git, rule, EvidenceStage::Land, std::slice::from_ref(commit));
        Ok(match first_evidence_gap(gaps.map_err(LandError::Git)?) {
            Some((commit, names)) => ControlFlow::Break(EvidenceChecked::EvidenceMissing { commit, names }),
            None => ControlFlow::Continue(()),
        })
    };
    Ok(land_batch_with(git, refs, squash, actor, gate)?.map_or_else(|refused| refused, EvidenceChecked::Done))
}

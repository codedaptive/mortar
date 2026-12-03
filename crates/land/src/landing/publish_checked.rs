//! publish_checked: publish under the repository's evidence rule, push on; publish_with_push_checked has the checks.
//! It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_with_push_checked, which runs git. Covered by the publish_zit tests
//! (evidence.rs) publish_checked_refuses_a_tip_without_ccjin_proven, publish_checked_refuses_a_member_without_approval,
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them,
//! a_moved_remote_with_its_evidence_is_taken_in_with_its_records and
//! a_moved_remote_without_its_evidence_is_not_taken_in.

use crate::evidence::EvidenceRule;
use crate::landing::{publish_with_push_checked, CheckedPublish, PublishAnswer, PublishError};
use crate::squash::LandRefs;
use gitio::Git;

/// publish_with_push_checked with push on, Done carrying publish's answer: Published, OriginMoved or
/// NothingToPublish (RemoteMissing as an error); NoRule, EvidenceMissing and OriginUnevidenced as it answers them.
pub fn publish_checked(
    git: &Git,
    refs: &LandRefs,
    actor: &str,
    rule: Option<&EvidenceRule>,
) -> Result<CheckedPublish<PublishAnswer>, PublishError> {
    Ok(match publish_with_push_checked(git, refs, actor, true, rule)? {
        CheckedPublish::Done(outcome) => CheckedPublish::Done(outcome.answer),
        CheckedPublish::NoRule => CheckedPublish::NoRule,
        CheckedPublish::EvidenceMissing { commit, names } => CheckedPublish::EvidenceMissing { commit, names },
        CheckedPublish::OriginUnevidenced { found, names } => CheckedPublish::OriginUnevidenced { found, names },
    })
}

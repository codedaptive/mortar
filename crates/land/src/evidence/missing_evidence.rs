//! missing_evidence: the rule's names each commit lacks. No unit test: it reads each commit's evidence with git;
//! missing_names_tests covers the choice. tests/evidence_zit (recording.rs) covers it: a commit with `approval`
//! recorded, under a rule asking `approval` and `ccjin-proven`, lacks exactly `ccjin-proven`.

use crate::evidence::{evidence_for, missing_names, EvidenceGap, EvidenceRule, EvidenceStage};
use gitio::{Git, GitError, Oid};

/// For each of `commits` in order, evidence_for it, then one gap per name of the rule's `land` (Land) or `publish`
/// (Publish) list it lacks, in rule order. A failure of evidence_for fails the whole answer.
pub fn missing_evidence(
    git: &Git,
    rule: &EvidenceRule,
    stage: EvidenceStage,
    commits: &[Oid],
) -> Result<Vec<EvidenceGap>, GitError> {
    let names = match stage {
        EvidenceStage::Land => &rule.land,
        EvidenceStage::Publish => &rule.publish,
    };
    let mut gaps = Vec::new();
    for commit in commits {
        let entries = evidence_for(git, commit)?;
        gaps.extend(
            missing_names(names, &entries).into_iter().map(|name| EvidenceGap { commit: commit.clone(), name }),
        );
    }
    Ok(gaps)
}

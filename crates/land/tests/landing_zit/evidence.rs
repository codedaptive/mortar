//! Landing through land_batch_checked under an evidence rule: a squash without `approval` is refused with nothing
//! written (integration unmoved, no landing state, the op log unchanged), and lands once `approval` is recorded for
//! it; with no rule the answer is NoRule with nothing written, and a rule with both lists empty lands.

use crate::fixture::{refs, state_text, Fixture, ACTOR, ID_A, SQUASH_FILES};
use land::{land_batch_checked, record_evidence, BatchLandAnswer, EvidenceChecked, EvidenceRule, RecordEvidenceAnswer};
use oplog::oplog_path;

fn rule(land: &[&str], publish: &[&str]) -> EvidenceRule {
    EvidenceRule {
        land: land.iter().map(|name| name.to_string()).collect(),
        publish: publish.iter().map(|name| name.to_string()).collect(),
    }
}

/// The op log's bytes, empty when there is no log yet.
fn log_bytes(fx: &Fixture) -> Vec<u8> {
    std::fs::read(oplog_path(&fx.common)).unwrap_or_default()
}

#[test]
fn land_batch_checked_refuses_a_squash_without_approval_and_lands_it_with_approval() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let rule = rule(&["approval"], &["ccjin-proven"]);
    let log = log_bytes(&fx);
    let refused = land_batch_checked(&fx.git, &refs(), &squash, ACTOR, Some(&rule)).unwrap();
    let missing = EvidenceChecked::EvidenceMissing { commit: squash.commit.clone(), names: vec!["approval".to_string()] };
    assert_eq!(refused, missing);
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(log_bytes(&fx), log);

    let recorded = record_evidence(&fx.git, "approval", &squash.commit, ACTOR, "reviewed", None).unwrap();
    assert!(matches!(recorded, RecordEvidenceAnswer::Recorded { .. }), "{recorded:?}");
    let landed = land_batch_checked(&fx.git, &refs(), &squash, ACTOR, Some(&rule)).unwrap();
    assert_eq!(landed, EvidenceChecked::Done(BatchLandAnswer::Landed { integration: squash.commit.clone() }));
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &fx.base, &squash.commit)));
}

#[test]
fn land_batch_checked_with_no_rule_or_an_empty_rule() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let log = log_bytes(&fx);
    assert_eq!(land_batch_checked(&fx.git, &refs(), &squash, ACTOR, None).unwrap(), EvidenceChecked::NoRule);
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(log_bytes(&fx), log);

    let empty = rule(&[], &[]);
    let landed = land_batch_checked(&fx.git, &refs(), &squash, ACTOR, Some(&empty)).unwrap();
    assert_eq!(landed, EvidenceChecked::Done(BatchLandAnswer::Landed { integration: squash.commit.clone() }));
    assert_eq!(fx.branch("integration"), squash.commit);
}

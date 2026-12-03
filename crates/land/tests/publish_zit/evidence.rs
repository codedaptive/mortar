//! Publishing through publish_checked under the rule {land: [approval], publish: [ccjin-proven]}: refused when the
//! batch tip lacks `ccjin-proven`, and when a member's squash lacks `approval`, with nothing pushed, nothing moved and
//! no push intent opened; published with both, the bare remote then holding both records at the local ids. A remote
//! someone else moved, with its `ccjin-proven` record pushed beside it, is taken in with that record (OriginMoved);
//! without the record it is not taken in (OriginUnevidenced): local main unmoved and the landing still in flight.

use crate::fixture::{refs, state_text, Fixture, ACTOR, ID_A};
use crate::plain_git::{plain, set_identity};
use gitio::{Git, Oid};
use land::{publish_checked, record_evidence, CheckedPublish, EvidenceRule, PublishAnswer, RecordEvidenceAnswer};
use oplog::{read_op_log, RefMove};

fn rule() -> EvidenceRule {
    EvidenceRule { land: vec!["approval".to_string()], publish: vec!["ccjin-proven".to_string()] }
}

/// Records `name` for `commit` in the repository of `git` with land's record_evidence; the record commit's id.
fn record(git: &Git, name: &str, commit: &Oid) -> Oid {
    let answer = record_evidence(git, name, commit, ACTOR, "", None).unwrap();
    assert!(matches!(answer, RecordEvidenceAnswer::Recorded { .. }), "{answer:?}");
    git.read_ref(&format!("refs/wuji/evidence/{commit}/{name}")).unwrap().unwrap()
}

/// Each ref under refs/wuji/evidence/ in the bare remote as (id, refname), read with plain git.
fn remote_records(fx: &Fixture) -> Vec<(String, String)> {
    let out = plain(&fx.remote.repo, &["for-each-ref", "--format=%(objectname) %(refname)", "refs/wuji/evidence/"], &[]);
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| {
            let (id, refname) = line.split_once(' ').unwrap();
            (id.to_string(), refname.to_string())
        })
        .collect()
}

/// Nothing was published: both mains at the base, the landing in flight, no publish-push record, no record pushed.
fn assert_nothing_published(fx: &Fixture, squash: &Oid) {
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, squash, &fx.base, squash)));
    assert_eq!(fx.push_log(), vec![]);
    assert_eq!(remote_records(fx), vec![]);
}

#[test]
fn publish_checked_refuses_a_tip_without_ccjin_proven() {
    let (fx, squash) = Fixture::landed();
    record(&fx.git, "approval", &squash.commit);
    let answer = publish_checked(&fx.git, &refs(), ACTOR, Some(&rule())).unwrap();
    let missing = CheckedPublish::EvidenceMissing { commit: squash.commit.clone(), names: vec!["ccjin-proven".into()] };
    assert_eq!(answer, missing);
    assert_nothing_published(&fx, &squash.commit);
}

#[test]
fn publish_checked_refuses_a_member_without_approval() {
    let (fx, squash) = Fixture::landed();
    // A fast-forward landing: the batch tip is the squash itself.
    record(&fx.git, "ccjin-proven", &squash.commit);
    let answer = publish_checked(&fx.git, &refs(), ACTOR, Some(&rule())).unwrap();
    let missing = CheckedPublish::EvidenceMissing { commit: squash.commit.clone(), names: vec!["approval".into()] };
    assert_eq!(answer, missing);
    assert_nothing_published(&fx, &squash.commit);
}

#[test]
fn publish_checked_publishes_with_both_records_and_the_remote_holds_them() {
    let (fx, squash) = Fixture::landed();
    let approval = record(&fx.git, "approval", &squash.commit);
    let proven = record(&fx.git, "ccjin-proven", &squash.commit);
    let answer = publish_checked(&fx.git, &refs(), ACTOR, Some(&rule())).unwrap();
    assert_eq!(answer, CheckedPublish::Done(PublishAnswer::Published { origin: squash.commit.clone() }));
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    let approval_ref = format!("refs/wuji/evidence/{}/approval", squash.commit);
    let proven_ref = format!("refs/wuji/evidence/{}/ccjin-proven", squash.commit);
    assert_eq!(
        remote_records(&fx),
        vec![(approval.to_string(), approval_ref.clone()), (proven.to_string(), proven_ref.clone())]
    );
    let intent = read_op_log(&fx.common).unwrap().records.into_iter().find(|r| r.kind == "publish-push").unwrap();
    let main = RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: squash.commit.clone() };
    let created = |refname: String, new: Oid| RefMove { refname, old: None, new };
    assert_eq!(intent.moves, vec![main, created(approval_ref, approval), created(proven_ref, proven)]);
}

#[test]
fn a_moved_remote_with_its_evidence_is_taken_in_with_its_records() {
    let (fx, _) = Fixture::landed();
    let moved = fx.someone_else_pushes("main");
    let clone = fx.elsewhere.path.join("other");
    // The clone has no identity of its own; record_evidence's commit takes it from the repository's config.
    set_identity(&clone);
    plain(&clone, &["config", "user.name", "Other"], &[]);
    plain(&clone, &["config", "user.email", "other@host"], &[]);
    let remote_record = record(&Git::new(&clone), "ccjin-proven", &moved);
    let refname = format!("refs/wuji/evidence/{moved}/ccjin-proven");
    plain(&clone, &["push", "origin", &format!("{refname}:{refname}")], &[]);
    let answer = publish_checked(&fx.git, &refs(), ACTOR, Some(&rule())).unwrap();
    assert_eq!(answer, CheckedPublish::Done(PublishAnswer::OriginMoved { found: moved.clone() }));
    assert_eq!(fx.branch("main"), moved);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.read_ref(&refname).unwrap(), Some(remote_record));
}

#[test]
fn a_moved_remote_without_its_evidence_is_not_taken_in() {
    let (fx, squash) = Fixture::landed();
    let moved = fx.someone_else_pushes("main");
    let answer = publish_checked(&fx.git, &refs(), ACTOR, Some(&rule())).unwrap();
    assert_eq!(answer, CheckedPublish::OriginUnevidenced { found: moved.clone(), names: vec!["ccjin-proven".into()] });
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing_json(), Some(state_text(ID_A, &squash.commit, &fx.base, &squash.commit)));
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/evidence/{moved}/ccjin-proven")).unwrap(), None);
}

//! `ccwuji publish` under the config's evidence rule (SPEC-land 10 "Where it is checked", 04) through the binary,
//! with a throwaway bare `origin`: refused on both forms without the batch tip's publish evidence and with no rule,
//! nothing pushed or moved; published once recorded, the push carrying the evidence refs; a remote someone else moved
//! to a commit without the publish evidence refused with the local origin unmoved.
use super::fixture::Landing;
use crate::json::{check, Report};
use gitio::{Git, Oid};

const MAIN: &str = "refs/heads/main";

/// `ccwuji publish`, plain and with --no-push, each answering `exit` and `outcome`.
fn both_forms(s: &Landing, exit: i32, outcome: &str) -> Vec<Report> {
    [&[][..], &["--no-push"][..]].into_iter()
        .map(|words| check(s.command("publish", None).args(words).output().unwrap(), "publish", exit, outcome))
        .collect()
}

fn remote(s: &Landing, refname: &str) -> Option<Oid> { Git::new(s.bare.clone()).read_ref(refname).unwrap() }

#[test]
fn publish_without_the_publish_evidence_is_refused_on_both_forms_and_publishes_once_recorded() {
    let s = Landing::new(false);
    s.rule(&["--require-land", "approval", "--require-publish", "ccjin-proven"]);
    let commit = s.squash.commit.as_str();
    s.evidence(&["add", "approval", commit], 0, "recorded");
    s.land();
    let before = s.observe();
    for r in both_forms(&s, 3, "evidence-missing") {
        assert_eq!(r.text("commit"), commit);
        assert_eq!(r.strings("missing"), &["ccjin-proven"]);
        assert!(!r.flag("pushed"));
        assert_eq!(s.observe(), before);
    }
    s.evidence(&["add", "ccjin-proven", commit], 0, "recorded");
    assert!(s.run("publish", None, 0, "published").flag("pushed"));
    assert_eq!(remote(&s, MAIN), Some(s.squash.commit.clone()));
    for name in ["approval", "ccjin-proven"] {
        let refname = format!("refs/wuji/evidence/{commit}/{name}");
        assert_eq!(remote(&s, &refname), s.f.git.read_ref(&refname).unwrap(), "{name}");
        assert!(remote(&s, &refname).is_some(), "{name}");
    }
}

#[test]
fn publish_with_no_evidence_rule_is_refused_on_both_forms_with_nothing_pushed() {
    let s = Landing::new(false);
    s.land();
    s.rule(&[]);
    let before = s.observe();
    for r in both_forms(&s, 3, "no-evidence-rule") {
        assert!(!r.flag("pushed"));
        assert_eq!(s.observe(), before);
    }
    assert_eq!(remote(&s, MAIN), Some(s.f.base.clone()));
}

#[test]
fn publish_against_a_remote_moved_to_an_unevidenced_commit_is_refused_with_the_local_origin_unmoved() {
    let s = Landing::new(false);
    s.rule(&["--require-publish", "ccjin-proven"]);
    let commit = s.squash.commit.as_str();
    s.land();
    s.evidence(&["add", "ccjin-proven", commit], 0, "recorded");
    let found = s.remote_move();
    let r = s.run("publish", None, 3, "origin-unevidenced");
    assert_eq!(r.text("found"), found.as_str());
    assert_eq!(r.strings("missing"), &["ccjin-proven"]);
    assert!(!r.flag("pushed"));
    assert_eq!(s.f.git.read_ref(MAIN).unwrap(), Some(s.f.base.clone()));
    assert_eq!(s.tip(), s.squash.commit);
    assert_eq!(remote(&s, MAIN), Some(found));
}

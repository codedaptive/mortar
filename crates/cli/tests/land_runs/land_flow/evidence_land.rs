//! `ccwuji land` under the config's evidence rule (SPEC-land 10 "Where it is checked") through the binary: refused
//! without the rule's land evidence and landed once it is recorded; refused with no rule. A refusal moves nothing.
use super::fixture::Landing;

#[test]
fn land_without_the_rules_land_evidence_is_refused_and_lands_once_it_is_recorded() {
    let s = Landing::without_remote(true);
    s.rule(&["--require-land", "approval", "--require-publish", "ccjin-proven"]);
    let commit = s.squash.commit.as_str();
    let before = s.observe();
    let r = s.run("land", Some(commit), 3, "evidence-missing");
    assert_eq!(r.text("commit"), commit);
    assert_eq!(r.strings("missing"), &["approval"]);
    assert_eq!(s.tip(), s.f.base);
    assert_eq!(s.observe(), before);
    s.evidence(&["add", "approval", commit], 0, "recorded");
    s.land();
    assert_eq!(s.tip(), s.squash.commit);
}

#[test]
fn land_with_no_evidence_rule_is_refused_with_integration_unmoved() {
    let s = Landing::without_remote(true);
    s.rule(&[]);
    let before = s.observe();
    let r = s.run("land", Some(s.squash.commit.as_str()), 3, "no-evidence-rule");
    assert!(r.text("next").contains("--require-none"), "{}", r.text("next"));
    assert_eq!(s.tip(), s.f.base);
    assert_eq!(s.observe(), before);
}

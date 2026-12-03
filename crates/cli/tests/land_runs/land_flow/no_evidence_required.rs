//! The "no evidence required" line (SPEC-land 10 "The rule"): land, publish and `ccwuji guard status` end every answer
//! with it under a rule with both lists empty, and never under a rule that asks for evidence.
use super::fixture::{Landing, NO_EVIDENCE};

#[test]
fn land_publish_and_guard_status_end_with_the_no_evidence_line_only_under_an_empty_rule() {
    let s = Landing::new(false);
    let commit = s.squash.commit.as_str();
    let rows: [(&str, Option<&str>, &str); 3] =
        [("land", Some(commit), "landed"), ("publish", None, "published"), ("guard", Some("status"), "not-installed")];
    for (verb, word, outcome) in rows {
        let r = s.run(verb, word, 0, outcome);
        assert_eq!(r.strings("lines").last().map(String::as_str), Some(NO_EVIDENCE), "{verb}");
    }
    s.rule(&["--require-publish", "ccjin-proven"]);
    let r = s.run("guard", Some("status"), 0, "not-installed");
    assert!(!r.strings("lines").iter().any(|line| line == NO_EVIDENCE), "{}", r.lines());
}

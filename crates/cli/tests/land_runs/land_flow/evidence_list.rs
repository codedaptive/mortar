//! `ccwuji evidence list` (SPEC-cli 06, SPEC-land 10 "The rule") through the binary: a commit's records and the names
//! the config's rule still needs, by stage; with no rule the no-rule line and `missing` null; with both lists empty
//! the no-evidence-required line. It writes nothing.
use super::fixture::{Landing, NO_EVIDENCE};
use crate::json::Value;

const NO_RULE: &str = "no evidence rule is set";

fn missing(name: &str, stage: &str) -> Value {
    Value::Object(vec![("name".into(), Value::Text(name.into())), ("stage".into(), Value::Text(stage.into()))])
}

fn names(records: &[Value]) -> Vec<&Value> {
    records.iter().map(|record| match record {
        Value::Object(members) => &members.iter().find(|(key, _)| key == "name").unwrap().1,
        other => panic!("not a record: {other:?}"),
    }).collect()
}

#[test]
fn evidence_list_names_the_records_and_each_name_the_rule_still_needs_by_stage() {
    let s = Landing::without_remote(false);
    s.rule(&["--require-land", "approval", "--require-publish", "ccjin-proven"]);
    let commit = s.squash.commit.as_str();
    let before = s.observe();
    let r = s.evidence(&["list", commit], 0, "listed");
    assert!(r.strings("records").is_empty());
    assert_eq!(r.items("missing"), &[missing("approval", "land"), missing("ccjin-proven", "publish")]);
    assert_eq!(s.observe(), before);
    s.evidence(&["add", "approval", commit], 0, "recorded");
    for word in [commit, s.squash.change_id.as_str()] {
        let r = s.evidence(&["list", word], 0, "listed");
        assert_eq!(r.strings("lines")[0], format!("evidence for {commit}"));
        assert_eq!(names(r.items("records")), [&Value::Text("approval".into())]);
        assert_eq!(r.items("missing"), &[missing("ccjin-proven", "publish")]);
    }
}

#[test]
fn evidence_list_with_no_rule_or_an_empty_rule_says_so_in_place_of_a_missing_list() {
    let rows: [(&[&str], &str); 2] = [(&[], NO_RULE), (&["--require-none"], NO_EVIDENCE)];
    for (rule, line) in rows {
        let s = Landing::without_remote(false);
        s.rule(rule);
        let commit = s.squash.commit.as_str();
        s.evidence(&["add", "approval", commit], 0, "recorded");
        let r = s.evidence(&["list", commit], 0, "listed");
        assert_eq!(r.strings("lines").last().map(String::as_str), Some(line), "{rule:?}");
        assert_eq!(names(r.items("records")), [&Value::Text("approval".into())], "{rule:?}");
        if rule.is_empty() {
            assert!(r.is_null("missing"));
            assert!(r.text("next").contains("--require-none"), "{}", r.text("next"));
        } else {
            assert!(r.strings("missing").is_empty());
        }
    }
}

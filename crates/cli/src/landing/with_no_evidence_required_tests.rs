//! with_no_evidence_required: the line appended only for a rule with both lists empty; the line's text is SPEC-land
//! 10's, written out.

use land::EvidenceRule;

use super::with_no_evidence_required;
use crate::report::{ExitCode, Report};

fn report() -> Report {
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec!["the land lock is held".to_string()],
        owner: Some("pid 7".to_string()),
        next: "repeat later".to_string(),
        fields: Vec::new(),
    }
}

fn rule(land: &[&str], publish: &[&str]) -> Option<EvidenceRule> {
    let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect();
    Some(EvidenceRule { land: names(land), publish: names(publish) })
}

#[test]
fn only_an_empty_rule_adds_the_line() {
    let added = Report {
        lines: vec![
            "the land lock is held".to_string(),
            "no evidence required by this repository's rule".to_string(),
        ],
        ..report()
    };
    let rows = [
        ("both lists empty", rule(&[], &[]), added),
        ("no rule", None, report()),
        ("a land name", rule(&["approval"], &[]), report()),
        ("a publish name", rule(&[], &["ccjin-proven"]), report()),
        ("both", rule(&["approval"], &["ccjin-proven"]), report()),
    ];
    for (name, rule, expected) in rows {
        assert_eq!(with_no_evidence_required(report(), rule.as_ref()), expected, "{name}");
    }
}

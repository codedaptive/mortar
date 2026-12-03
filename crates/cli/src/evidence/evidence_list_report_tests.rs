//! evidence_list_report: the records, the unreadable entries, then what the rule still needs, under no rule, an
//! empty rule and a rule with names, with the JSON `records` and `missing`.

use gitio::Oid;
use land::{EvidenceEntry, EvidenceRecord, EvidenceRule};

use super::evidence_list_report;
use crate::report::{ExitCode, OutValue};

const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
const TREE: &str = "0123456789abcdef0123456789abcdef01234567";
const APPROVAL_JSON: &str = "{\"name\":\"approval\",\"commit\":\"abcdef0123456789abcdef0123456789abcdef01\",\"tree\":\
                             \"0123456789abcdef0123456789abcdef01234567\",\"actor\":\"alice\",\"time\":\
                             \"2026-12-03T10:00:00Z\",\"detail\":\"read it\",\"file\":null}";
const SMOKE_JSON: &str = "{\"name\":\"smoke\",\"commit\":\"abcdef0123456789abcdef0123456789abcdef01\",\"tree\":\
                          \"0123456789abcdef0123456789abcdef01234567\",\"actor\":\"bob\",\"time\":\
                          \"2026-12-03T11:00:00Z\",\"detail\":\"\",\"file\":null}";
const NO_RULE_NEXT: &str =
    "set one with ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none";
const ADD_NEXT: &str = "record each missing name once it holds: ccwuji evidence add <name> \
                        abcdef0123456789abcdef0123456789abcdef01 --actor <name>";

fn approval() -> EvidenceEntry {
    EvidenceEntry::Record(EvidenceRecord {
        name: "approval".to_string(),
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(TREE).unwrap(),
        actor: "alice".to_string(),
        time: "2026-12-03T10:00:00Z".to_string(),
        detail: "read it".to_string(),
        file: None,
    })
}

fn quiet() -> EvidenceEntry {
    EvidenceEntry::Record(EvidenceRecord {
        name: "smoke".to_string(),
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(TREE).unwrap(),
        actor: "bob".to_string(),
        time: "2026-12-03T11:00:00Z".to_string(),
        detail: String::new(),
        file: None,
    })
}

fn garbage() -> EvidenceEntry {
    EvidenceEntry::Unreadable {
        name: "ccjin-proven".to_string(),
        refname: format!("refs/wuji/evidence/{COMMIT}/ccjin-proven"),
        why: "evidence.json cannot be parsed".to_string(),
    }
}

fn rule(land: &[&str], publish: &[&str]) -> EvidenceRule {
    let names = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
    EvidenceRule { land: names(land), publish: names(publish) }
}

/// One case: the entries and rule given, then the lines, next, `records` and `missing` expected.
struct Row {
    entries: Vec<EvidenceEntry>,
    rule: Option<EvidenceRule>,
    lines: Vec<&'static str>,
    next: &'static str,
    records: OutValue,
    missing: OutValue,
}

fn raw(values: &[&str]) -> OutValue {
    OutValue::Raw(values.iter().map(|value| value.to_string()).collect())
}

#[test]
fn evidence_list_report_lists_records_then_what_the_rule_needs() {
    let head = "evidence for abcdef0123456789abcdef0123456789abcdef01";
    let approval_line = "approval: recorded by alice at 2026-12-03T10:00:00Z; read it";
    let garbage_line = "ccjin-proven: unreadable, so counted as missing: evidence.json cannot be parsed";
    let rows = vec![
        Row {
            entries: vec![approval()],
            rule: None,
            lines: vec![head, approval_line, "no evidence rule is set"],
            next: NO_RULE_NEXT,
            records: raw(&[APPROVAL_JSON]),
            missing: OutValue::Null,
        },
        Row {
            entries: vec![],
            rule: Some(rule(&[], &[])),
            lines: vec![
                head,
                "no evidence is recorded for this commit",
                "no evidence required by this repository's rule",
            ],
            next: "nothing to do",
            records: raw(&[]),
            missing: raw(&[]),
        },
        Row {
            entries: vec![approval(), quiet()],
            rule: Some(rule(&["approval"], &["smoke"])),
            lines: vec![
                head,
                approval_line,
                "smoke: recorded by bob at 2026-12-03T11:00:00Z",
                "nothing missing: every name the rule asks for is recorded",
            ],
            next: "nothing to do",
            records: raw(&[APPROVAL_JSON, SMOKE_JSON]),
            missing: raw(&[]),
        },
        Row {
            entries: vec![approval(), garbage()],
            rule: Some(rule(&["approval", "review"], &["ccjin-proven", "review"])),
            lines: vec![
                head,
                approval_line,
                garbage_line,
                "missing review, which land checks",
                "missing ccjin-proven, which publish checks",
            ],
            next: ADD_NEXT,
            records: raw(&[APPROVAL_JSON]),
            missing: raw(&["{\"name\":\"review\",\"stage\":\"land\"}", "{\"name\":\"ccjin-proven\",\"stage\":\"publish\"}"]),
        },
    ];
    for Row { entries, rule, lines, next, records, missing } in rows {
        let report = evidence_list_report(&Oid::parse(COMMIT).unwrap(), &entries, rule.as_ref());
        assert_eq!(
            (report.verb.as_str(), report.exit, report.outcome.as_str(), report.owner),
            ("evidence", ExitCode::Done, "listed", None),
            "{rule:?}"
        );
        assert_eq!(report.lines, lines.iter().map(|line| line.to_string()).collect::<Vec<_>>(), "{rule:?}");
        assert_eq!(report.next, next, "{rule:?}");
        assert_eq!(
            report.fields,
            vec![("records".to_string(), records), ("missing".to_string(), missing)],
            "{rule:?}"
        );
    }
}

//! evidence_add_report: each of record_evidence's answers as its exit, outcome, lines, owner, next and fields.

use gitio::Oid;
use land::{EvidenceAttachment, EvidenceEntry, EvidenceRecord, RecordEvidenceAnswer};

use super::evidence_add_report;
use crate::report::{ExitCode, OutValue, Report};

const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
const TREE: &str = "0123456789abcdef0123456789abcdef01234567";
const REF: &str = "refs/wuji/evidence/abcdef0123456789abcdef0123456789abcdef01/approval";

fn record(detail: &str, file: Option<EvidenceAttachment>) -> EvidenceRecord {
    EvidenceRecord {
        name: "approval".to_string(),
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(TREE).unwrap(),
        actor: "alice".to_string(),
        time: "2026-12-03T10:00:00Z".to_string(),
        detail: detail.to_string(),
        file,
    }
}

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

fn record_object(detail: &str) -> OutValue {
    OutValue::Object(vec![
        ("name".to_string(), text("approval")),
        ("commit".to_string(), text(COMMIT)),
        ("tree".to_string(), text(TREE)),
        ("actor".to_string(), text("alice")),
        ("time".to_string(), text("2026-12-03T10:00:00Z")),
        ("detail".to_string(), text(detail)),
        ("file".to_string(), OutValue::Null),
    ])
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str, record: OutValue) -> Report {
    Report {
        verb: "evidence".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: vec![("ref".to_string(), text(REF)), ("record".to_string(), record)],
    }
}

#[test]
fn evidence_add_report_answers_each_outcome() {
    let refname = REF.to_string();
    let read_back = record("read it", None);
    let standing = record("looked", Some(EvidenceAttachment { name: "notes.txt".to_string(), size: 7 }));
    let rows: Vec<(RecordEvidenceAnswer, Option<&EvidenceRecord>, Report)> = vec![
        (
            RecordEvidenceAnswer::Recorded { refname: refname.clone() },
            Some(&read_back),
            report(ExitCode::Done, "recorded", &[&format!("recorded {REF}")], None, "nothing to do", record_object("read it")),
        ),
        (
            RecordEvidenceAnswer::Recorded { refname: refname.clone() },
            None,
            report(ExitCode::Done, "recorded", &[&format!("recorded {REF}")], None, "nothing to do", OutValue::Null),
        ),
        (
            RecordEvidenceAnswer::AlreadyRecorded { refname: refname.clone() },
            Some(&read_back),
            report(
                ExitCode::Done,
                "already-recorded",
                &[&format!("already recorded: {REF} holds the same detail and file; nothing was written")],
                None,
                "nothing to do",
                record_object("read it"),
            ),
        ),
        (
            RecordEvidenceAnswer::Differs { refname: refname.clone(), standing: EvidenceEntry::Record(standing) },
            Some(&read_back),
            report(
                ExitCode::Refused,
                "differs",
                &[
                    &format!("a different record stands at {REF}; nothing was written"),
                    "the record that stands: recorded by alice at 2026-12-03T10:00:00Z, detail \"looked\", file \
                     notes.txt (7 bytes)",
                ],
                Some("alice"),
                "a record is written once and never replaced: record under another name, or ask alice, who recorded \
                 the one that stands",
                OutValue::Object(vec![
                    ("name".to_string(), text("approval")),
                    ("commit".to_string(), text(COMMIT)),
                    ("tree".to_string(), text(TREE)),
                    ("actor".to_string(), text("alice")),
                    ("time".to_string(), text("2026-12-03T10:00:00Z")),
                    ("detail".to_string(), text("looked")),
                    (
                        "file".to_string(),
                        OutValue::Object(vec![
                            ("name".to_string(), text("notes.txt")),
                            ("size".to_string(), OutValue::Number(7)),
                        ]),
                    ),
                ]),
            ),
        ),
        (
            RecordEvidenceAnswer::Differs {
                refname,
                standing: EvidenceEntry::Unreadable {
                    name: "approval".to_string(),
                    refname: REF.to_string(),
                    why: "evidence.json cannot be parsed".to_string(),
                },
            },
            None,
            report(
                ExitCode::Refused,
                "differs",
                &[
                    &format!("a different record stands at {REF}; nothing was written"),
                    "the record that stands cannot be read: evidence.json cannot be parsed",
                ],
                None,
                "a record is written once and never replaced: record under another name",
                OutValue::Null,
            ),
        ),
    ];
    for (answer, read_back, expected) in rows {
        assert_eq!(evidence_add_report(&answer, read_back), expected, "{answer:?}");
    }
}

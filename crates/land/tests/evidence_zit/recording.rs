//! Recording evidence and reading it back, for real: a record written and read back (its fields, its ref, its
//! parentless commit, its tree and message, checked with plain git), a repeat with the same detail and bytes answered
//! AlreadyRecorded with nothing written, a repeat with another detail or other bytes answered Differs with nothing
//! written, records that are not evidence listed as unreadable, and the gaps missing_evidence finds in both stages.

use crate::fixture::{Fixture, ACTOR};
use land::{
    evidence_for, missing_evidence, record_evidence, EvidenceAttachment, EvidenceEntry, EvidenceFile, EvidenceGap,
    EvidenceRule, EvidenceStage, RecordEvidenceAnswer,
};
use oplog::OpPhase;

fn file(name: &str, bytes: &[u8]) -> EvidenceFile {
    EvidenceFile { name: name.to_string(), bytes: bytes.to_vec() }
}

/// True when `time` has the shape YYYY-MM-DDTHH:MM:SSZ.
fn is_utc_time(time: &str) -> bool {
    let shape = "dddd-dd-ddTdd:dd:ddZ";
    time.len() == shape.len()
        && time.bytes().zip(shape.bytes()).all(|(t, s)| if s == b'd' { t.is_ascii_digit() } else { t == s })
}

#[test]
fn a_record_is_written_once_and_read_back_with_every_field() {
    let fx = Fixture::new();
    let refname = format!("refs/wuji/evidence/{}/approval", fx.base);
    let answer = record_evidence(&fx.git, "approval", &fx.base, ACTOR, "reviewed", Some(&file("review.txt", b"ok\n")));
    assert_eq!(answer.unwrap(), RecordEvidenceAnswer::Recorded { refname: refname.clone() });

    let record_commit = fx.rev(&refname);
    let base_tree = fx.rev(&format!("{}^{{tree}}", fx.base));
    let commit_text = fx.out(&["cat-file", "commit", &record_commit]);
    assert!(!commit_text.contains("\nparent "), "{commit_text}");
    // The message is stored as given, with no newline added.
    assert!(commit_text.ends_with(&format!("\n\nevidence approval for {}", fx.base)), "{commit_text}");
    let names = fx.out(&["ls-tree", "--name-only", &record_commit]);
    assert_eq!(names, "attachment\nevidence.json\n");
    assert_eq!(fx.out(&["cat-file", "blob", &format!("{record_commit}:attachment")]), "ok\n");

    let entries = evidence_for(&fx.git, &fx.base).unwrap();
    let [EvidenceEntry::Record(record)] = entries.as_slice() else { panic!("{entries:?}") };
    assert_eq!(
        (record.name.as_str(), record.commit.as_str(), record.tree.as_str(), record.actor.as_str()),
        ("approval", fx.base.as_str(), base_tree.as_str(), ACTOR)
    );
    assert_eq!(record.detail, "reviewed");
    assert_eq!(record.file, Some(EvidenceAttachment { name: "review.txt".to_string(), size: 3 }));
    assert!(is_utc_time(&record.time), "{}", record.time);
    let json = fx.out(&["cat-file", "blob", &format!("{record_commit}:evidence.json")]);
    let expected = format!(
        "{{\"name\":\"approval\",\"commit\":\"{}\",\"tree\":\"{base_tree}\",\"actor\":\"{ACTOR}\",\"time\":\"{}\",\
         \"detail\":\"reviewed\",\"file\":{{\"name\":\"review.txt\",\"size\":3}}}}\n",
        fx.base, record.time
    );
    assert_eq!(json, expected);

    let ops = fx.evidence_ops();
    let phases: Vec<OpPhase> = ops.iter().map(|op| op.phase).collect();
    assert_eq!(phases, [OpPhase::Intent, OpPhase::Done]);
    assert_eq!(ops[1].key, format!("evidence-record:{refname}:{record_commit}"));
    assert_eq!(ops[1].reason, format!("evidence approval for {}", fx.base));
}

#[test]
fn a_repeat_with_the_same_detail_and_bytes_is_already_recorded_and_writes_nothing() {
    let fx = Fixture::new();
    let rows = [("approval", None), ("ccjin-proven", Some(file("run.json", b"{}\n")))];
    for (name, attached) in rows {
        let refname = format!("refs/wuji/evidence/{}/{name}", fx.base);
        let first = record_evidence(&fx.git, name, &fx.base, ACTOR, "ok", attached.as_ref()).unwrap();
        assert_eq!(first, RecordEvidenceAnswer::Recorded { refname: refname.clone() }, "{name}");
        let (at, ops) = (fx.rev(&refname), fx.evidence_ops().len());
        let again = record_evidence(&fx.git, name, &fx.base, "someone@else", "ok", attached.as_ref()).unwrap();
        assert_eq!(again, RecordEvidenceAnswer::AlreadyRecorded { refname: refname.clone() }, "{name}");
        assert_eq!(fx.rev(&refname), at, "{name}: the ref moved");
        assert_eq!(fx.evidence_ops().len(), ops, "{name}: an op record was written");
    }
}

#[test]
fn a_repeat_with_another_detail_or_other_bytes_differs_and_writes_nothing() {
    let fx = Fixture::new();
    let refname = format!("refs/wuji/evidence/{}/approval", fx.base);
    let first = record_evidence(&fx.git, "approval", &fx.base, ACTOR, "ok", Some(&file("r.txt", b"one\n"))).unwrap();
    assert_eq!(first, RecordEvidenceAnswer::Recorded { refname: refname.clone() });
    let standing = evidence_for(&fx.git, &fx.base).unwrap().remove(0);
    let (at, ops) = (fx.rev(&refname), fx.evidence_ops().len());
    let rows = [
        ("another detail", "not ok", Some(file("r.txt", b"one\n"))),
        ("other bytes", "ok", Some(file("r.txt", b"two\n"))),
        ("no file", "ok", None),
    ];
    for (row, detail, attached) in rows {
        let answer = record_evidence(&fx.git, "approval", &fx.base, ACTOR, detail, attached.as_ref()).unwrap();
        let expected = RecordEvidenceAnswer::Differs { refname: refname.clone(), standing: standing.clone() };
        assert_eq!(answer, expected, "{row}");
        assert_eq!(fx.rev(&refname), at, "{row}: the ref moved");
        assert_eq!(fx.evidence_ops().len(), ops, "{row}: an op record was written");
    }
}

/// `entries` is exactly one Unreadable entry, named `want`, at `at`.
fn assert_unreadable(entries: &[EvidenceEntry], want: &str, at: &str) {
    let one = matches!(entries, [EvidenceEntry::Unreadable { name, refname, .. }] if name == want && refname == at);
    assert!(one, "{entries:?}");
}

#[test]
fn records_that_are_not_evidence_are_listed_as_unreadable() {
    let fx = Fixture::new();
    let garbage = format!("refs/wuji/evidence/{}/approval", fx.base);
    fx.hand_record(&garbage, "not json\n");
    let entries = evidence_for(&fx.git, &fx.base).unwrap();
    assert_unreadable(&entries, "approval", &garbage);

    // The base's own record, set by hand under the other commit: bound to another commit and tree.
    record_evidence(&fx.git, "docs", &fx.base, ACTOR, "", None).unwrap();
    let moved = format!("refs/wuji/evidence/{}/docs", fx.other);
    fx.out(&["update-ref", &moved, &fx.rev(&format!("refs/wuji/evidence/{}/docs", fx.base))]);
    let entries = evidence_for(&fx.git, &fx.other).unwrap();
    assert_unreadable(&entries, "docs", &moved);
}

#[test]
fn missing_evidence_names_each_rule_name_a_commit_lacks() {
    let fx = Fixture::new();
    record_evidence(&fx.git, "approval", &fx.base, ACTOR, "", None).unwrap();
    let rule = EvidenceRule {
        land: vec!["approval".to_string(), "ccjin-proven".to_string()],
        publish: vec!["approval".to_string()],
    };
    let land = missing_evidence(&fx.git, &rule, EvidenceStage::Land, std::slice::from_ref(&fx.base)).unwrap();
    assert_eq!(land, [EvidenceGap { commit: fx.base.clone(), name: "ccjin-proven".to_string() }]);
    let publish = missing_evidence(&fx.git, &rule, EvidenceStage::Publish, std::slice::from_ref(&fx.base)).unwrap();
    assert!(publish.is_empty(), "{publish:?}");
}

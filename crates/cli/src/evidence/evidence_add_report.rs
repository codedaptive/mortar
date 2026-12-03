//! evidence_add_report: the answer of `ccwuji evidence add`, from land's record_evidence answer (SPEC-cli 06; SPEC-land
//! 10 "An evidence record").

use land::{EvidenceEntry, EvidenceRecord, RecordEvidenceAnswer};

use super::record_value;
use crate::report::{ExitCode, OutValue, Report};

const VERB: &str = "evidence";

/// - Recorded: exit 0, outcome "recorded", the line naming the ref.
/// - AlreadyRecorded: exit 0, outcome "already-recorded", the ref holds the same detail and file; nothing written.
/// - Differs: exit 3, outcome "differs", nothing written, naming the record that stands (its actor, time, detail and
///   file; or why it cannot be read), owner its actor; next: a record is written once and never replaced, so record
///   under another name, or ask its actor.
///
/// Fields `ref` and `record`: for Recorded and AlreadyRecorded `read_back` (the record read again after the write),
/// for Differs the standing record; null when there is none to show (not read back, or unreadable).
pub fn evidence_add_report(answer: &RecordEvidenceAnswer, read_back: Option<&EvidenceRecord>) -> Report {
    let (refname, exit, outcome, lines, record) = match answer {
        RecordEvidenceAnswer::Recorded { refname } => {
            (refname, ExitCode::Done, "recorded", vec![format!("recorded {refname}")], read_back)
        }
        RecordEvidenceAnswer::AlreadyRecorded { refname } => (
            refname,
            ExitCode::Done,
            "already-recorded",
            vec![format!("already recorded: {refname} holds the same detail and file; nothing was written")],
            read_back,
        ),
        RecordEvidenceAnswer::Differs { refname, standing } => {
            return differs(refname, standing);
        }
    };
    Report {
        verb: VERB.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines,
        owner: None,
        next: "nothing to do".to_string(),
        fields: fields(refname, record),
    }
}

fn differs(refname: &str, standing: &EvidenceEntry) -> Report {
    let first = format!("a different record stands at {refname}; nothing was written");
    let (line, owner, record) = match standing {
        EvidenceEntry::Record(record) => {
            let file = record.file.as_ref().map_or(String::new(), |file| {
                format!(", file {} ({} bytes)", file.name, file.size)
            });
            (
                format!(
                    "the record that stands: recorded by {} at {}, detail {:?}{file}",
                    record.actor, record.time, record.detail
                ),
                Some(record.actor.clone()),
                Some(record),
            )
        }
        EvidenceEntry::Unreadable { why, .. } => (format!("the record that stands cannot be read: {why}"), None, None),
    };
    let next = match &owner {
        Some(actor) => format!(
            "a record is written once and never replaced: record under another name, or ask {actor}, who recorded \
             the one that stands"
        ),
        None => "a record is written once and never replaced: record under another name".to_string(),
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "differs".to_string(),
        lines: vec![first, line],
        owner,
        next,
        fields: fields(refname, record),
    }
}

fn fields(refname: &str, record: Option<&EvidenceRecord>) -> Vec<(String, OutValue)> {
    vec![
        ("ref".to_string(), OutValue::Text(refname.to_string())),
        ("record".to_string(), record.map_or(OutValue::Null, record_value)),
    ]
}

//! encode_evidence_record: an EvidenceRecord as the text of evidence.json. encode_evidence_record_tests covers it;
//! decode_evidence_record_tests reads its text back.

use crate::evidence::EvidenceRecord;
use oplog::write_json_string;
use std::fmt::Write;

/// One JSON object with no whitespace and a trailing newline, keys in this order: name, commit, tree, actor, time,
/// detail, file. Strings are written by oplog's write_json_string; file is `{"name":<string>,"size":<number>}` or
/// null.
pub(crate) fn encode_evidence_record(record: &EvidenceRecord) -> String {
    let mut out = String::from("{\"name\":");
    write_json_string(&mut out, &record.name);
    for (key, value) in [
        ("commit", record.commit.as_str()),
        ("tree", record.tree.as_str()),
        ("actor", record.actor.as_str()),
        ("time", record.time.as_str()),
        ("detail", record.detail.as_str()),
    ] {
        // Writing to a String cannot fail.
        let _ = write!(out, ",\"{key}\":");
        write_json_string(&mut out, value);
    }
    out.push_str(",\"file\":");
    match &record.file {
        Some(file) => {
            out.push_str("{\"name\":");
            write_json_string(&mut out, &file.name);
            let _ = write!(out, ",\"size\":{}}}", file.size);
        }
        None => out.push_str("null"),
    }
    out.push_str("}\n");
    out
}

//! record_json: one evidence record as JSON text, one element of `ccwuji evidence list`'s `records` array. The report
//! holds an array of objects only as already-encoded values (OutValue::Raw), so the list encodes each record here;
//! `evidence add`'s single `record` is record_value's object, with the same members.

use land::EvidenceRecord;
use oplog::write_json_string;

/// `{"name":..,"commit":..,"tree":..,"actor":..,"time":..,"detail":..,"file":{"name":..,"size":n}}`, file null when
/// no file was attached; strings quoted by oplog::write_json_string, no spaces.
pub fn record_json(record: &EvidenceRecord) -> String {
    let mut out = String::from("{");
    for (index, (key, value)) in [
        ("name", record.name.as_str()),
        ("commit", record.commit.as_str()),
        ("tree", record.tree.as_str()),
        ("actor", record.actor.as_str()),
        ("time", record.time.as_str()),
        ("detail", record.detail.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        if index > 0 {
            out.push(',');
        }
        write_json_string(&mut out, key);
        out.push(':');
        write_json_string(&mut out, value);
    }
    out.push_str(",\"file\":");
    match &record.file {
        Some(file) => {
            out.push_str("{\"name\":");
            write_json_string(&mut out, &file.name);
            out.push_str(&format!(",\"size\":{}}}", file.size));
        }
        None => out.push_str("null"),
    }
    out.push('}');
    out
}

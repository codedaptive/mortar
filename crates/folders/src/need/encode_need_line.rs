//! One widening as a line of needs.jsonl.
//! Pure; encode_need_line_tests exercises it.

use oplog::write_json_string;

use super::NeedRecord;

/// `r` as one JSON object with no newline, keys in the order time, zone, request, path, gap, actor; `request`
/// None is null.
pub(crate) fn encode_need_line(r: &NeedRecord) -> String {
    let mut out = format!("{{\"time\":{},\"zone\":", r.time);
    write_json_string(&mut out, &r.zone);
    out.push_str(",\"request\":");
    match &r.request {
        Some(request) => write_json_string(&mut out, request),
        None => out.push_str("null"),
    }
    out.push_str(",\"path\":");
    write_json_string(&mut out, &r.path);
    out.push_str(&format!(",\"gap\":{},\"actor\":", r.gap));
    write_json_string(&mut out, &r.actor);
    out.push('}');
    out
}

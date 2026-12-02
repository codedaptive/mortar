//! The text of needs.jsonl as its records and a count of the lines that are not one.
//! Pure; parse_need_log_tests exercises it.

use oplog::{parse_json, JsonValue};

use super::{NeedLog, NeedRecord};

/// Each line of `text` that is not blank (empty or only whitespace) is one record or one unreadable line. A line
/// reads only as a JSON object with exactly the keys time (a number), zone, path, actor (strings), request (a
/// string or null) and gap (a boolean), each once; anything else, a torn last line included, counts as unreadable.
pub(crate) fn parse_need_log(text: &str) -> NeedLog {
    let mut log = NeedLog::default();
    for line in text.split('\n').filter(|line| !line.trim().is_empty()) {
        match decode_line(line) {
            Some(record) => log.records.push(record),
            None => log.unreadable += 1,
        }
    }
    log
}

fn decode_line(line: &str) -> Option<NeedRecord> {
    let JsonValue::Object(members) = parse_json(line).ok()? else {
        return None;
    };
    if members.len() != 6 {
        return None;
    }
    // Six members, and each of the six keys below must occur exactly once: so none is repeated and none is extra.
    let member = |key: &str| {
        let mut found = members.iter().filter(|(k, _)| k == key).map(|(_, v)| v);
        found.next().filter(|_| found.next().is_none())
    };
    let string = |key: &str| match member(key) {
        Some(JsonValue::String(s)) => Some(s.clone()),
        _ => None,
    };
    Some(NeedRecord {
        time: match member("time")? {
            JsonValue::Number(n) => *n,
            _ => return None,
        },
        zone: string("zone")?,
        request: match member("request")? {
            JsonValue::String(s) => Some(s.clone()),
            JsonValue::Null => None,
            _ => return None,
        },
        path: string("path")?,
        gap: match member("gap")? {
            JsonValue::Bool(b) => *b,
            _ => return None,
        },
        actor: string("actor")?,
    })
}

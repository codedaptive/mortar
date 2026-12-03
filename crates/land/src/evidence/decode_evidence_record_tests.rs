//! decode_evidence_record: the round trip through encode_evidence_record over several records (with and without a
//! file, empty and escaped strings), a hand-written text with whitespace and its keys reordered, and a refusal for
//! each way the text is not a record, each row reported on its own.

use super::{decode_evidence_record, encode_evidence_record, EvidenceAttachment, EvidenceRecord};
use gitio::Oid;

const C: &str = "1111111111111111111111111111111111111111";
const T: &str = "2222222222222222222222222222222222222222";

fn record(name: &str, actor: &str, detail: &str, file: Option<(&str, u64)>) -> EvidenceRecord {
    EvidenceRecord {
        name: name.to_string(),
        commit: Oid::parse(C).unwrap(),
        tree: Oid::parse(T).unwrap(),
        actor: actor.to_string(),
        time: "2025-12-03T00:00:00Z".to_string(),
        detail: detail.to_string(),
        file: file.map(|(name, size)| EvidenceAttachment { name: name.to_string(), size }),
    }
}

/// A record's text with `name`, `commit` and `file` given as raw JSON, the rest fixed.
fn text(name: &str, commit: &str, file: &str) -> String {
    format!(
        "{{\"name\":{name},\"commit\":{commit},\"tree\":\"{T}\",\"actor\":\"a\",\"time\":\"t\",\"detail\":\"\",\"file\":{file}}}\n"
    )
}

#[test]
fn decode_evidence_record_reads_back_what_encode_writes_and_refuses_any_other_shape() {
    let records = [
        record("approval", "reviewer@host", "", None),
        record("ccjin-proven", "a\"b\\c", "ran \u{1} tabs\there", Some(("run.json", 0))),
        record("x", "", "ünïcode", Some(("a \"quoted\" name", u64::MAX))),
    ];
    let mut failures: Vec<String> = records
        .iter()
        .filter_map(|given| {
            let back = decode_evidence_record(&encode_evidence_record(given));
            (back.as_ref() != Ok(given)).then(|| format!("round trip of {given:?} gave {back:?}"))
        })
        .collect();
    let by_hand = format!(
        "{{ \"file\": {{\"size\": 7, \"name\": \"f\"}}, \"detail\": \"d\", \"time\": \"2025-12-03T00:00:00Z\",\n  \
         \"actor\": \"reviewer@host\", \"tree\": \"{T}\", \"commit\": \"{C}\", \"name\": \"approval\" }}"
    );
    let expected = record("approval", "reviewer@host", "d", Some(("f", 7)));
    if decode_evidence_record(&by_hand) != Ok(expected) {
        failures.push(format!("by hand: {:?}", decode_evidence_record(&by_hand)));
    }
    let refusals = [
        ("not JSON", "not json".to_string()),
        ("cut short", "{\"name\":\"approval\"".to_string()),
        ("not an object", "[]".to_string()),
        ("a key missing", text("\"approval\"", &format!("\"{C}\""), "null").replace(",\"detail\":\"\"", "")),
        ("an unknown key", text("\"approval\"", &format!("\"{C}\""), "null").replace("{\"name\"", "{\"x\":1,\"name\"")),
        ("a key twice", text("\"approval\"", &format!("\"{C}\""), "null").replace("{\"name\"", "{\"actor\":\"b\",\"name\"")),
        ("a name not a string", text("7", &format!("\"{C}\""), "null")),
        ("a bad name", text("\"Approval\"", &format!("\"{C}\""), "null")),
        ("a commit not an object id", text("\"approval\"", "\"abc\"", "null")),
        ("a commit not a string", text("\"approval\"", "null", "null")),
        ("file a string", text("\"approval\"", &format!("\"{C}\""), "\"f\"")),
        ("file without size", text("\"approval\"", &format!("\"{C}\""), "{\"name\":\"f\"}")),
        ("file size a string", text("\"approval\"", &format!("\"{C}\""), "{\"name\":\"f\",\"size\":\"1\"}")),
        ("file with another key", text("\"approval\"", &format!("\"{C}\""), "{\"name\":\"f\",\"size\":1,\"x\":1}")),
    ];
    for (row, given) in refusals {
        if let Ok(read) = decode_evidence_record(&given) {
            failures.push(format!("{row}: {given:?} was read as {read:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

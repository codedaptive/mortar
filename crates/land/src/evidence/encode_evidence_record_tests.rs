//! encode_evidence_record: a record with no file and one with a file whose strings need escapes, each against text
//! written out by hand.

use super::{encode_evidence_record, EvidenceAttachment, EvidenceRecord};
use gitio::Oid;

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn encode_evidence_record_writes_the_keys_in_order_with_no_whitespace() {
    let rows = [
        (
            "no file",
            EvidenceRecord {
                name: "approval".to_string(),
                commit: oid("1111111111111111111111111111111111111111"),
                tree: oid("2222222222222222222222222222222222222222"),
                actor: "reviewer@host".to_string(),
                time: "2025-12-03T00:00:00Z".to_string(),
                detail: String::new(),
                file: None,
            },
            "{\"name\":\"approval\",\"commit\":\"1111111111111111111111111111111111111111\",\"tree\":\"2222222222222222222222222222222222222222\",\"actor\":\"reviewer@host\",\"time\":\"2025-12-03T00:00:00Z\",\"detail\":\"\",\"file\":null}\n",
        ),
        (
            "a file and strings needing escapes",
            EvidenceRecord {
                name: "ccjin-proven".to_string(),
                commit: oid("3333333333333333333333333333333333333333"),
                tree: oid("4444444444444444444444444444444444444444"),
                actor: "a\"b".to_string(),
                time: "2024-02-29T12:30:05Z".to_string(),
                detail: "ran \\all\\ \u{1}".to_string(),
                file: Some(EvidenceAttachment { name: "run\t1.json".to_string(), size: 1234 }),
            },
            "{\"name\":\"ccjin-proven\",\"commit\":\"3333333333333333333333333333333333333333\",\"tree\":\"4444444444444444444444444444444444444444\",\"actor\":\"a\\\"b\",\"time\":\"2024-02-29T12:30:05Z\",\"detail\":\"ran \\\\all\\\\ \\u0001\",\"file\":{\"name\":\"run\\t1.json\",\"size\":1234}}\n",
        ),
    ];
    for (row, record, expected) in rows {
        assert_eq!(encode_evidence_record(&record), expected, "{row}");
    }
}

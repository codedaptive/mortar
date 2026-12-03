//! record_value: every member of the record, the file as an object or null.

use gitio::Oid;
use land::{EvidenceAttachment, EvidenceRecord};

use super::record_value;
use crate::report::OutValue;

const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

#[test]
fn record_value_holds_each_member_in_order() {
    let record = |file: Option<EvidenceAttachment>| EvidenceRecord {
        name: "approval".to_string(),
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(TREE).unwrap(),
        actor: "alice".to_string(),
        time: "2026-12-03T10:00:00Z".to_string(),
        detail: "read it".to_string(),
        file,
    };
    let members = |file: OutValue| {
        OutValue::Object(vec![
            ("name".to_string(), text("approval")),
            ("commit".to_string(), text(COMMIT)),
            ("tree".to_string(), text(TREE)),
            ("actor".to_string(), text("alice")),
            ("time".to_string(), text("2026-12-03T10:00:00Z")),
            ("detail".to_string(), text("read it")),
            ("file".to_string(), file),
        ])
    };
    let rows = [
        (record(None), members(OutValue::Null)),
        (
            record(Some(EvidenceAttachment { name: "receipt.txt".to_string(), size: 12 })),
            members(OutValue::Object(vec![
                ("name".to_string(), text("receipt.txt")),
                ("size".to_string(), OutValue::Number(12)),
            ])),
        ),
    ];
    for (record, expected) in rows {
        assert_eq!(record_value(&record), expected, "{record:?}");
    }
}

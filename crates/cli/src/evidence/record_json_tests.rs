//! record_json: the record as one JSON object, the file as an object or null, text quoted.

use gitio::Oid;
use land::{EvidenceAttachment, EvidenceRecord};

use super::record_json;

const COMMIT: &str = "abcdef0123456789abcdef0123456789abcdef01";
const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn record_json_writes_each_member_in_order() {
    let record = |detail: &str, file: Option<EvidenceAttachment>| EvidenceRecord {
        name: "approval".to_string(),
        commit: Oid::parse(COMMIT).unwrap(),
        tree: Oid::parse(TREE).unwrap(),
        actor: "alice".to_string(),
        time: "2026-12-03T10:00:00Z".to_string(),
        detail: detail.to_string(),
        file,
    };
    let rows = [
        (
            record("", None),
            "{\"name\":\"approval\",\"commit\":\"abcdef0123456789abcdef0123456789abcdef01\",\"tree\":\
             \"0123456789abcdef0123456789abcdef01234567\",\"actor\":\"alice\",\"time\":\"2026-12-03T10:00:00Z\",\
             \"detail\":\"\",\"file\":null}",
        ),
        (
            record("said \"ok\"", Some(EvidenceAttachment { name: "receipt.txt".to_string(), size: 12 })),
            "{\"name\":\"approval\",\"commit\":\"abcdef0123456789abcdef0123456789abcdef01\",\"tree\":\
             \"0123456789abcdef0123456789abcdef01234567\",\"actor\":\"alice\",\"time\":\"2026-12-03T10:00:00Z\",\
             \"detail\":\"said \\\"ok\\\"\",\"file\":{\"name\":\"receipt.txt\",\"size\":12}}",
        ),
    ];
    for (record, expected) in rows {
        assert_eq!(record_json(&record), expected, "{record:?}");
    }
}

//! decode_evidence: absent is no rule, else exactly land and publish lists; every refusal names evidence.

use land::EvidenceRule;
use oplog::JsonValue as V;

use super::decode_evidence;

fn list(items: &[&str]) -> V {
    V::Array(items.iter().map(|s| V::String(s.to_string())).collect())
}

fn object(members: Vec<(&str, V)>) -> V {
    V::Object(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// What decode_evidence answers for one slot.
type Decoded = Result<Option<EvidenceRule>, String>;

#[test]
fn decode_evidence_cases() {
    let rule = |land: &[&str], publish: &[&str]| EvidenceRule {
        land: land.iter().map(|s| s.to_string()).collect(),
        publish: publish.iter().map(|s| s.to_string()).collect(),
    };
    let rows: Vec<(Option<V>, Decoded)> = vec![
        (None, Ok(None)),
        (
            Some(object(vec![("publish", list(&["ccjin-proven"])), ("land", list(&["approval"]))])),
            Ok(Some(rule(&["approval"], &["ccjin-proven"]))),
        ),
        (Some(object(vec![("land", list(&[])), ("publish", list(&[]))])), Ok(Some(rule(&[], &[])))),
        (Some(V::Null), Err("evidence is not an object".to_string())),
        (Some(list(&["approval"])), Err("evidence is not an object".to_string())),
        (Some(object(vec![("land", list(&[]))])), Err("missing key \"evidence.publish\"".to_string())),
        (Some(object(vec![("publish", list(&[]))])), Err("missing key \"evidence.land\"".to_string())),
        (
            Some(object(vec![("land", list(&[])), ("publish", list(&[])), ("save", list(&[]))])),
            Err("unknown key \"save\" in evidence".to_string()),
        ),
        (
            Some(object(vec![("land", V::String("approval".to_string())), ("publish", list(&[]))])),
            Err("evidence.land is not an array of strings".to_string()),
        ),
        (
            Some(object(vec![("land", list(&[])), ("publish", V::Array(vec![V::Number(1)]))])),
            Err("evidence.publish item 0 is not a string".to_string()),
        ),
    ];
    for (slot, expected) in rows {
        let shown = format!("{slot:?}");
        assert_eq!(decode_evidence(slot), expected, "{shown}");
    }
}

//! missing_names: names missing in rule order, an unreadable entry (such as a record whose tree does not match) still
//! missing, every name present, and an empty rule, each row reported on its own.

use super::{missing_names, EvidenceEntry, EvidenceRecord};
use gitio::Oid;

fn record(name: &str) -> EvidenceEntry {
    EvidenceEntry::Record(EvidenceRecord {
        name: name.to_string(),
        commit: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        actor: "a".to_string(),
        time: "2025-12-03T00:00:00Z".to_string(),
        detail: String::new(),
        file: None,
    })
}

fn unreadable(name: &str) -> EvidenceEntry {
    EvidenceEntry::Unreadable {
        name: name.to_string(),
        refname: format!("refs/wuji/evidence/1111111111111111111111111111111111111111/{name}"),
        why: "its tree does not match".to_string(),
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn missing_names_lists_each_rule_name_no_readable_record_carries() {
    let rows = [
        ("none recorded", names(&["approval", "ccjin-proven"]), vec![], names(&["approval", "ccjin-proven"])),
        (
            "one of two recorded, rule order kept",
            names(&["ccjin-proven", "approval", "docs"]),
            vec![record("approval")],
            names(&["ccjin-proven", "docs"]),
        ),
        ("an unreadable entry still missing", names(&["approval"]), vec![unreadable("approval")], names(&["approval"])),
        ("all present", names(&["approval", "docs"]), vec![record("docs"), record("approval")], vec![]),
        ("an empty rule", vec![], vec![unreadable("approval"), record("docs")], vec![]),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, rule, entries, expected)| {
            let actual = missing_names(rule, entries);
            (actual != *expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

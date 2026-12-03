//! is_evidence_name: names in and out of the rule (length 1 to 40; lowercase letters, digits and `-`), each row
//! reported on its own.

use super::is_evidence_name;

#[test]
fn is_evidence_name_takes_lowercase_letters_digits_and_dashes_from_1_to_40_characters() {
    let forty = "a".repeat(40);
    let forty_one = "a".repeat(41);
    let rows: [(&str, &str, bool); 10] = [
        ("empty", "", false),
        ("40 characters", &forty, true),
        ("41 characters", &forty_one, false),
        ("uppercase", "Approval", false),
        ("underscore", "ccjin_proven", false),
        ("slash", "a/b", false),
        ("dot", "a.b", false),
        ("digits only", "123", true),
        ("approval", "approval", true),
        ("ccjin-proven", "ccjin-proven", true),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, name, expected)| is_evidence_name(name) != *expected)
        .map(|(row, name, expected)| format!("{row}: {name:?} expected {expected}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

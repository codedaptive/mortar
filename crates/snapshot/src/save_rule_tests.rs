use crate::save_rule::SaveRule;
use std::path::PathBuf;

#[test]
fn save_rule_default_is_the_empty_rule() {
    assert_eq!(SaveRule::default(), SaveRule { allowed: vec![], named: vec![], refuse: vec![] });
}

#[test]
fn save_rules_differing_in_one_field_are_unequal() {
    let base = SaveRule { allowed: vec![PathBuf::from("src")], named: vec![], refuse: vec!["*.pem".to_string()] };
    let rows: [(&str, SaveRule); 3] = [
        ("allowed", SaveRule { allowed: vec![PathBuf::from("docs")], ..base.clone() }),
        ("named", SaveRule { named: vec![PathBuf::from("src/a")], ..base.clone() }),
        ("refuse", SaveRule { refuse: vec!["*.key".to_string()], ..base.clone() }),
    ];
    for (field, changed) in rows {
        assert_ne!(changed, base, "only {field} changed");
    }
}

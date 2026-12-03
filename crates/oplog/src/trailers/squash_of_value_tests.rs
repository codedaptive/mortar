//! Squash-Of reads the Wuji spelling first, falling back to the old spelling without parsing values.

use super::squash_of_value;

/// One case: its name, the trailer pairs, and the expected value.
type Row<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>);

#[test]
fn new_spelling_wins_else_old() {
    let rows: [Row; 8] = [
        ("new only", &[("Wuji-Squash-Of", "new")], Some("new")),
        ("old only", &[("Mortar-Squash-Of", "old")], Some("old")),
        (
            "both, old last",
            &[("Wuji-Squash-Of", "new"), ("Mortar-Squash-Of", "old")],
            Some("new"),
        ),
        ("both, old first", &[("Mortar-Squash-Of", "old"), ("Wuji-Squash-Of", "new")], Some("new")),
        (
            "malformed old",
            &[("Wuji-Squash-Of", "0123456789abcdef0123456789abcdef01234567"), ("Mortar-Squash-Of", "not-a-commit")],
            Some("0123456789abcdef0123456789abcdef01234567"),
        ),
        (
            "malformed new",
            &[("Wuji-Squash-Of", "not-a-commit"), ("Mortar-Squash-Of", "0123456789abcdef0123456789abcdef01234567")],
            Some("not-a-commit"),
        ),
        ("absent", &[("Wuji-Zone", "oplog")], None),
        ("empty", &[], None),
    ];
    for (name, list, expected) in rows {
        let pairs: Vec<(String, String)> = list.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        assert_eq!(squash_of_value(&pairs), expected, "{name}");
    }
}

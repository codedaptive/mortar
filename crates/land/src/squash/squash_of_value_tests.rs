//! Both squash-of spellings, their precedence, and git's case-insensitive keys.

use super::squash_of_value::squash_of_value;

/// One row: case name, trailer pairs, the expected squash-of.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>);

#[test]
fn squash_of_value_cases() {
    let cases: &[Case] = &[
        ("new", &[("Wuji-Squash-Of", "new")], Some("new")),
        ("old", &[("Mortar-Squash-Of", "old")], Some("old")),
        ("new then old", &[("Wuji-Squash-Of", "new"), ("Mortar-Squash-Of", "old")], Some("new")),
        ("old then new", &[("Mortar-Squash-Of", "old"), ("Wuji-Squash-Of", "new")], Some("new")),
        ("repeated new", &[("Wuji-Squash-Of", "first"), ("Wuji-Squash-Of", "last")], Some("last")),
        ("repeated old", &[("Mortar-Squash-Of", "first"), ("Mortar-Squash-Of", "last")], Some("last")),
        ("mixed case new", &[("wUjI-sQuAsH-oF", "new")], Some("new")),
        ("mixed case old", &[("mOrTaR-sQuAsH-oF", "old")], Some("old")),
        ("neither", &[("Mortar-Zone", "land")], None),
    ];
    for (case, pairs, expected) in cases {
        let trailers: Vec<_> = pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        assert_eq!(squash_of_value(&trailers), *expected, "{case}");
    }
}

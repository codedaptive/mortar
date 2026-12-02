//! trailer_value: the last pair of the new key wins, else the last of the old key, keys matched
//! case-insensitively and whole.

use super::trailer_value;

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

/// One case: its name, the trailer pairs, the value expected.
type Row<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>);

#[test]
fn new_spelling_wins_else_old() {
    let rows: [Row; 8] = [
        ("new only", &[("Wuji-Zone", "oplog")], Some("oplog")),
        ("old only", &[("Mortar-Zone", "join")], Some("join")),
        ("both, old last", &[("Wuji-Zone", "oplog"), ("Mortar-Zone", "join")], Some("oplog")),
        ("repeated new, last wins", &[("Wuji-Zone", "a"), ("Mortar-Zone", "b"), ("Wuji-Zone", "c")], Some("c")),
        ("repeated old, last wins", &[("Mortar-Zone", "a"), ("Mortar-Zone", "b")], Some("b")),
        ("case-insensitive", &[("mortar-zone", "x"), ("WUJI-ZONE", "y")], Some("y")),
        ("prefix-only key no match", &[("Wuji-Zon", "x"), ("Wuji-Zone-Extra", "y"), ("Mortar", "z")], None),
        ("empty", &[], None),
    ];
    for (name, list, expected) in rows {
        assert_eq!(trailer_value(&pairs(list), "Wuji-Zone", "Mortar-Zone"), expected, "{name}");
    }
}

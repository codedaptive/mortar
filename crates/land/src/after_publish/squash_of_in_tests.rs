//! squash_of_in: zone selection and both spellings of the zone and squash-of trailers (Wuji- wins, else the old
//! Mortar- one), keys written out as the literals a commit carries.

use super::squash_of_in;

/// One row: case name, trailer pairs, the expected squash-of.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>);

#[test]
fn squash_of_in_cases() {
    let cases: &[Case] = &[
        ("this zone", &[("Wuji-Zone", "land"), ("Wuji-Squash-Of", "new")], Some("new")),
        ("old squash-of spelling", &[("Wuji-Zone", "land"), ("Mortar-Squash-Of", "old")], Some("old")),
        ("old zone spelling", &[("Mortar-Zone", "land"), ("Wuji-Squash-Of", "new")], Some("new")),
        ("all old spellings", &[("Mortar-Zone", "land"), ("Mortar-Squash-Of", "old")], Some("old")),
        (
            "both squash-of spellings",
            &[("Wuji-Zone", "land"), ("Wuji-Squash-Of", "new"), ("Mortar-Squash-Of", "old")],
            Some("new"),
        ),
        ("both zone spellings", &[("Wuji-Zone", "join"), ("Mortar-Zone", "land"), ("Wuji-Squash-Of", "new")], None),
        ("other zone", &[("Wuji-Zone", "join"), ("Wuji-Squash-Of", "new")], None),
        ("no zone", &[("Wuji-Squash-Of", "new")], None),
        ("no squash", &[("Wuji-Zone", "land"), ("Mortar-Request", "r1")], None),
        ("no trailers", &[], None),
        ("zone prefix", &[("Wuji-Zone", "landing"), ("Wuji-Squash-Of", "new")], None),
        ("lowercase", &[("wuji-zone", "land"), ("wuji-squash-of", "new")], Some("new")),
        ("mixed case", &[("WUJI-ZONE", "land"), ("wUjI-Squash-Of", "new")], Some("new")),
        ("later other zone", &[("Wuji-Zone", "land"), ("Wuji-Squash-Of", "new"), ("Wuji-Zone", "join")], None),
        ("later this zone", &[("Wuji-Zone", "join"), ("Wuji-Zone", "land"), ("Wuji-Squash-Of", "new")], Some("new")),
        (
            "last squash",
            &[("Wuji-Zone", "land"), ("Wuji-Squash-Of", "first"), ("Wuji-Squash-Of", "last")],
            Some("last"),
        ),
    ];
    for (case, pairs, expected) in cases {
        let trailers: Vec<_> = pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        assert_eq!(squash_of_in(&trailers, "land"), *expected, "{case}");
    }
}

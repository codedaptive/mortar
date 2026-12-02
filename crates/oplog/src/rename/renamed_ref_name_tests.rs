//! renamed_ref_name: each old prefix maps to its new one; every other name maps to nothing.

use super::renamed_ref_name;

#[test]
fn each_name_maps_to_its_new_name() {
    let rows = [
        ("refs/mortar/a", Some("refs/wuji/a")),
        ("refs/mortar/nested/b", Some("refs/wuji/nested/b")),
        ("refs/mortar-backup/x", Some("refs/wuji-backup/x")),
        ("refs/mortar-backup/nested/y", Some("refs/wuji-backup/nested/y")),
        ("refs/mortarx/a", None),
        ("refs/mortar", None),
        ("refs/wuji/a", None),
        ("refs/heads/mortar/a", None),
        ("", None),
    ];
    for (old, expected) in rows {
        assert_eq!(renamed_ref_name(old).as_deref(), expected, "{old}");
    }
}

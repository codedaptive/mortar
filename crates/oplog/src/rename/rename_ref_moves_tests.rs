//! rename_ref_moves: a create of the new name then a delete of the old, per ref in order, for SHA-1 and SHA-256.

use gitio::Oid;

use super::rename_ref_moves;
use crate::store::RefMove;

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.to_string(), old: old.map(oid), new: oid(new) }
}

#[test]
fn each_ref_plans_a_create_then_a_delete() {
    let a = "1111111111111111111111111111111111111111";
    let b = "2222222222222222222222222222222222222222222222222222222222222222";
    let z40 = "0000000000000000000000000000000000000000";
    let z64 = "0000000000000000000000000000000000000000000000000000000000000000";
    let rows = [
        ("none", vec![], vec![]),
        (
            "sha-1 old ref",
            vec![(oid(a), "refs/mortar/a".into())],
            vec![mv("refs/wuji/a", None, a), mv("refs/mortar/a", Some(a), z40)],
        ),
        (
            "two refs in order, sha-256 backup first",
            vec![(oid(b), "refs/mortar-backup/s".into()), (oid(a), "refs/mortar/n/b".into())],
            vec![
                mv("refs/wuji-backup/s", None, b),
                mv("refs/mortar-backup/s", Some(b), z64),
                mv("refs/wuji/n/b", None, a),
                mv("refs/mortar/n/b", Some(a), z40),
            ],
        ),
        ("a ref under neither prefix", vec![(oid(a), "refs/heads/main".into())], vec![]),
    ];
    for (case, refs, expected) in rows {
        assert_eq!(rename_ref_moves(&refs).unwrap(), expected, "{case}");
    }
}

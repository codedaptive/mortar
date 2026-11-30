use ccvcslib::{Expected, RefMove, Revision};

use crate::ref_moves_from_updates::ref_moves_from_updates;
use crate::{Oid, RefUpdate};

const A: &str = "0123456789abcdef0123456789abcdef01234567";
const B: &str = "abcdef0123456789abcdef0123456789abcdef01";
const ZERO: &str = "0000000000000000000000000000000000000000";
const ZERO_256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn converts_updates_to_moves() {
    let at = |id: &str| Expected::At(Revision(id.into()));
    let new = |id: &str| Some(Revision(id.into()));
    let cases = [
        ("update from a value", B, Some(A), at(A), new(B)),
        ("create: old None", A, None, Expected::MustNotExist, new(A)),
        ("create: old all-zero", A, Some(ZERO), Expected::MustNotExist, new(A)),
        ("delete: new all-zero", ZERO, Some(A), at(A), None),
        ("delete: new all-zero sha256", ZERO_256, Some(A), at(A), None),
        ("delete of a ref that must not exist", ZERO, None, Expected::MustNotExist, None),
    ];
    for (name, new_id, old_id, expected, moved_to) in cases {
        let update = RefUpdate {
            refname: "refs/heads/main".into(),
            new: Oid::parse(new_id).unwrap(),
            old: old_id.map(|id| Oid::parse(id).unwrap()),
        };
        let want = vec![RefMove { name: "refs/heads/main".into(), expected, new: moved_to }];
        assert_eq!(ref_moves_from_updates(&[update]), want, "{name}");
    }
}

#[test]
fn keeps_update_order() {
    let updates = ["refs/heads/z", "refs/heads/a"].map(|refname| RefUpdate {
        refname: refname.into(),
        new: Oid::parse(B).unwrap(),
        old: None,
    });
    let names: Vec<String> = ref_moves_from_updates(&updates).into_iter().map(|movement| movement.name).collect();
    assert_eq!(names, ["refs/heads/z", "refs/heads/a"]);
    assert_eq!(ref_moves_from_updates(&[]), Vec::<RefMove>::new());
}

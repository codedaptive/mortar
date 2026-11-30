use ccvcslib::{PushCheck, RefPush, Revision};

use crate::ref_pushes_from_push_refs::ref_pushes_from_push_refs;
use crate::{Oid, PushLease, PushRef};

const A: &str = "0123456789abcdef0123456789abcdef01234567";
const B: &str = "abcdef0123456789abcdef0123456789abcdef01";

#[test]
fn converts_push_refs_to_pushes() {
    let oid = |id: &str| Oid::parse(id).unwrap();
    let revision = |id: &str| Revision(id.into());
    let cases = [
        ("unleased set", Some(A), PushLease::Unleased, Some(revision(A)), PushCheck::FastForwardOnly),
        ("absent set", Some(A), PushLease::Absent, Some(revision(A)), PushCheck::MustNotExist),
        ("leased set", Some(A), PushLease::At(oid(B)), Some(revision(A)), PushCheck::At(revision(B))),
        ("leased delete", None, PushLease::At(oid(B)), None, PushCheck::At(revision(B))),
        ("unleased delete", None, PushLease::Unleased, None, PushCheck::FastForwardOnly),
    ];
    for (name, new, lease, local, check) in cases {
        let push_ref = PushRef { refname: "refs/heads/main".into(), new: new.map(oid), lease };
        let want = vec![RefPush { local, remote_ref: "refs/heads/main".into(), check }];
        assert_eq!(ref_pushes_from_push_refs(&[push_ref]), want, "{name}");
    }
}

#[test]
fn keeps_ref_order() {
    let refs = ["refs/heads/z", "refs/heads/a"].map(|refname| PushRef {
        refname: refname.into(),
        new: None,
        lease: PushLease::Unleased,
    });
    let names: Vec<String> = ref_pushes_from_push_refs(&refs).into_iter().map(|push| push.remote_ref).collect();
    assert_eq!(names, ["refs/heads/z", "refs/heads/a"]);
}

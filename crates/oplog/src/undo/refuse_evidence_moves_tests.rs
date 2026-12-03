//! refuse_evidence_moves: a move of a ref under refs/wuji/evidence/ is refused naming the first such ref; a
//! name that only looks like one is not.

use gitio::Oid;

use super::refuse_evidence_moves;
use crate::store::{OplogError, RefMove};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ZERO: &str = "0000000000000000000000000000000000000000";

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove {
        refname: refname.to_string(),
        old: old.map(|h| Oid::parse(h).unwrap()),
        new: Oid::parse(new).unwrap(),
    }
}

#[test]
fn refuses_the_first_evidence_move() {
    // (row, moves, the ref named in the refusal; None: allowed)
    let rows: Vec<(&str, Vec<RefMove>, Option<&str>)> = vec![
        ("no moves", vec![], None),
        ("a branch", vec![mv("refs/heads/x", None, A)], None),
        (
            "an evidence create",
            vec![mv("refs/wuji/evidence/c1/approval", None, A)],
            Some("refs/wuji/evidence/c1/approval"),
        ),
        (
            "an evidence delete",
            vec![mv("refs/wuji/evidence/c1/approval", Some(A), ZERO)],
            Some("refs/wuji/evidence/c1/approval"),
        ),
        ("a look-alike prefix", vec![mv("refs/wuji/evidencex/a", None, A)], None),
        ("the bare prefix", vec![mv("refs/wuji/evidence", None, A)], None),
        (
            "the first of two evidence moves",
            vec![
                mv("refs/heads/x", None, A),
                mv("refs/wuji/evidence/a/b", None, A),
                mv("refs/wuji/evidence/c/d", None, A),
            ],
            Some("refs/wuji/evidence/a/b"),
        ),
    ];
    for (row, moves, want) in rows {
        match (refuse_evidence_moves(&moves), want) {
            (Ok(()), None) => {}
            (Err(OplogError::EvidenceRecord { refname }), Some(want)) => {
                assert_eq!(refname, want, "row {row:?}: wrong ref named")
            }
            (got, want) => panic!("row {row:?}: got {got:?}, want refusal naming {want:?}"),
        }
    }
}

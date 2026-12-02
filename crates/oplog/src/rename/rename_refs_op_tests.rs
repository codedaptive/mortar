//! rename_refs_op: kind, actor, reason and the key built from the old refs in move order.

use gitio::Oid;

use super::rename_refs_op;
use crate::store::{Op, RefMove};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn the_op_carries_the_moves_and_a_key_from_the_old_refs() {
    let a = "1111111111111111111111111111111111111111";
    let b = "2222222222222222222222222222222222222222";
    let z = "0000000000000000000000000000000000000000";
    let moves = vec![
        RefMove { refname: "refs/wuji/a".into(), old: None, new: oid(a) },
        RefMove { refname: "refs/mortar/a".into(), old: Some(oid(a)), new: oid(z) },
        RefMove { refname: "refs/wuji-backup/s".into(), old: None, new: oid(b) },
        RefMove { refname: "refs/mortar-backup/s".into(), old: Some(oid(b)), new: oid(z) },
    ];
    let rows = [
        ("no moves", vec![], "rename-refs:"),
        (
            "two old refs",
            moves,
            "rename-refs:refs/mortar/a=1111111111111111111111111111111111111111,\
             refs/mortar-backup/s=2222222222222222222222222222222222222222",
        ),
    ];
    for (case, moves, key) in rows {
        let expected = Op {
            op_id: "op-7".into(),
            key: key.into(),
            kind: "rename-refs".into(),
            actor: "the-actor".into(),
            reason: "the rename's move: refs/mortar/* and refs/mortar-backup/* to refs/wuji/* and refs/wuji-backup/*"
                .into(),
            at: 1700000000,
            moves: moves.clone(),
        };
        assert_eq!(rename_refs_op(moves, "op-7".into(), 1700000000, "the-actor"), expected, "{case}");
    }
}

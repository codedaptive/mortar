//! requests_made: each distinct refs/heads/req/<zone>/ branch a done folder-branch op creates counts once.
//! Unit test: oplog's OpRecord and RefMove and gitio's Oid are plain data.

use gitio::Oid;
use oplog::{OpPhase, OpRecord, RefMove};

use super::requests_made;

fn op(kind: &str, phase: OpPhase, refname: &str, old: Option<char>) -> OpRecord {
    let oid = |c: char| Oid::parse(&c.to_string().repeat(40)).expect("a valid oid");
    OpRecord {
        op_id: "op".to_string(),
        key: "k".to_string(),
        kind: kind.to_string(),
        actor: "bob".to_string(),
        reason: "r".to_string(),
        at: 1,
        phase,
        moves: vec![RefMove { refname: refname.to_string(), old: old.map(oid), new: oid('b') }],
        result: None,
    }
}

#[test]
fn requests_made_counts_distinct_request_branches_made_in_the_zone() {
    let done = OpPhase::Done;
    let made = |refname: &str| op("folder-branch", OpPhase::Done, refname, None);
    let rows: Vec<(&str, Vec<OpRecord>, &str, u64)> = vec![
        ("no ops", vec![], "core", 0),
        ("one request made", vec![made("refs/heads/req/core/r1")], "core", 1),
        ("intent only", vec![op("folder-branch", OpPhase::Intent, "refs/heads/req/core/r1", None)], "core", 0),
        ("another kind", vec![op("folder-move", done, "refs/heads/req/core/r1", None)], "core", 0),
        ("ref already there", vec![op("folder-branch", done, "refs/heads/req/core/r1", Some('a'))], "core", 0),
        ("another zone", vec![made("refs/heads/req/web/w1")], "core", 0),
        ("zone a, ref under req/ab/", vec![made("refs/heads/req/ab/x")], "a", 0),
        ("zone ab, ref under req/ab/", vec![made("refs/heads/req/ab/x")], "ab", 1),
        ("same request made twice", vec![made("refs/heads/req/core/r1"), made("refs/heads/req/core/r1")], "core", 1),
        ("two requests", vec![made("refs/heads/req/core/r1"), made("refs/heads/req/core/r2")], "core", 2),
    ];
    for (name, ops, zone, expected) in rows {
        assert_eq!(requests_made(&ops, zone), expected, "{name}");
    }
}

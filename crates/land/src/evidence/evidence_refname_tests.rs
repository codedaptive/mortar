//! evidence_refname: the ref of a record, written out by hand.

use super::evidence_refname;
use gitio::Oid;

#[test]
fn evidence_refname_is_the_commit_folder_then_the_name() {
    let commit = Oid::parse("1234567890abcdef1234567890abcdef12345678").unwrap();
    let rows = [
        ("approval", "refs/wuji/evidence/1234567890abcdef1234567890abcdef12345678/approval"),
        ("ccjin-proven", "refs/wuji/evidence/1234567890abcdef1234567890abcdef12345678/ccjin-proven"),
    ];
    for (name, expected) in rows {
        assert_eq!(evidence_refname(&commit, name), expected, "{name}");
    }
}

//! evidence_prefix: the prefix of a commit's records, written out by hand, with its trailing slash.

use super::evidence_prefix;
use gitio::Oid;

#[test]
fn evidence_prefix_is_the_commit_folder_with_a_trailing_slash() {
    let commit = Oid::parse("1234567890abcdef1234567890abcdef12345678").unwrap();
    assert_eq!(evidence_prefix(&commit), "refs/wuji/evidence/1234567890abcdef1234567890abcdef12345678/");
}

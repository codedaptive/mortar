//! closed_snap_refs: a closed request's snapshot and attempt snapshot refs are picked; a request branch or an
//! attempt branch keeps them open, by exact name; a non-canonical branch under the try prefix does not; odd-shaped
//! snapshot refs and other refs are ignored; input order is kept.

use gitio::Oid;

use super::closed_snap_refs;
use crate::test_ref_pairs::{oid, refs};

const A: &str = "0123456789abcdef0123456789abcdef01234567";
const B: &str = "fedcba9876543210fedcba9876543210fedcba98";

#[test]
fn an_open_request_is_kept() {
    let input = refs(&[(A, "refs/heads/req/z/r"), (B, "refs/wuji/snap/z/r")]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn a_closed_request_is_picked() {
    let input = refs(&[(A, "refs/heads/zone/z"), (B, "refs/wuji/snap/z/r")]);
    assert_eq!(closed_snap_refs(&input), vec![("refs/wuji/snap/z/r".to_string(), oid(B))]);
}

#[test]
fn an_attempt_branch_keeps_it_open() {
    let input = refs(&[(B, "refs/wuji/snap/z/r"), (A, "refs/heads/try/z/r/1")]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn a_closed_requests_trysnap_ref_is_picked() {
    let input = refs(&[
        (A, "refs/heads/zone/z"),
        (B, "refs/wuji/trysnap/z/r/1"),
        (A, "refs/wuji/snap/z/r"),
        (A, "refs/wuji/trysnap/z/r/2"),
    ]);
    assert_eq!(
        closed_snap_refs(&input),
        vec![
            ("refs/wuji/trysnap/z/r/1".to_string(), oid(B)),
            ("refs/wuji/snap/z/r".to_string(), oid(A)),
            ("refs/wuji/trysnap/z/r/2".to_string(), oid(A)),
        ]
    );
}

#[test]
fn a_request_branch_keeps_snap_and_trysnap_refs() {
    let input = refs(&[(A, "refs/heads/req/z/r"), (B, "refs/wuji/snap/z/r"), (B, "refs/wuji/trysnap/z/r/1")]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn a_try_branch_keeps_snap_and_trysnap_refs() {
    let input = refs(&[(B, "refs/wuji/snap/z/r"), (B, "refs/wuji/trysnap/z/r/1"), (A, "refs/heads/try/z/r/2")]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

fn picked_beside(branch: &str) -> Vec<(String, Oid)> {
    closed_snap_refs(&refs(&[(A, branch), (B, "refs/wuji/snap/z/r"), (A, "refs/wuji/trysnap/z/r/1")]))
}

#[test]
fn a_try_branch_with_a_leading_zero_does_not_keep_it_open() {
    assert_eq!(
        picked_beside("refs/heads/try/z/r/01"),
        vec![("refs/wuji/snap/z/r".to_string(), oid(B)), ("refs/wuji/trysnap/z/r/1".to_string(), oid(A))]
    );
}

#[test]
fn a_try_branch_numbered_zero_does_not_keep_it_open() {
    assert_eq!(
        picked_beside("refs/heads/try/z/r/0"),
        vec![("refs/wuji/snap/z/r".to_string(), oid(B)), ("refs/wuji/trysnap/z/r/1".to_string(), oid(A))]
    );
}

#[test]
fn a_try_branch_nested_under_an_attempt_does_not_keep_it_open() {
    assert_eq!(
        picked_beside("refs/heads/try/z/r/1/x"),
        vec![("refs/wuji/snap/z/r".to_string(), oid(B)), ("refs/wuji/trysnap/z/r/1".to_string(), oid(A))]
    );
}

#[test]
fn a_try_branch_of_a_request_sharing_a_prefix_does_not_keep_it_open() {
    let input = refs(&[(A, "refs/heads/try/z/rx/1"), (B, "refs/wuji/trysnap/z/r/1"), (A, "refs/wuji/snap/z/r")]);
    assert_eq!(
        closed_snap_refs(&input),
        vec![("refs/wuji/trysnap/z/r/1".to_string(), oid(B)), ("refs/wuji/snap/z/r".to_string(), oid(A))]
    );
}

#[test]
fn a_ref_nested_under_the_request_branch_name_does_not_keep_it_open() {
    let input = refs(&[(A, "refs/heads/req/z/r/try-1"), (B, "refs/wuji/snap/z/r")]);
    assert_eq!(closed_snap_refs(&input), vec![("refs/wuji/snap/z/r".to_string(), oid(B))]);
}

#[test]
fn an_odd_shaped_trysnap_ref_is_ignored() {
    let input = refs(&[
        (A, "refs/wuji/trysnap/z/r"),
        (A, "refs/wuji/trysnap/z/r/"),
        (A, "refs/wuji/trysnap/z//1"),
        (A, "refs/wuji/trysnap//r/1"),
        (A, "refs/wuji/trysnap/z/r/1/extra"),
        (A, "refs/wuji/trysnap/z"),
    ]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn a_branch_sharing_a_prefix_does_not_keep_it_open() {
    let input = refs(&[(A, "refs/heads/req/z/rx"), (B, "refs/wuji/snap/z/r")]);
    assert_eq!(closed_snap_refs(&input), vec![("refs/wuji/snap/z/r".to_string(), oid(B))]);
}

#[test]
fn a_same_request_in_another_zone_does_not_keep_it_open() {
    let input = refs(&[(A, "refs/heads/req/y/r"), (B, "refs/wuji/snap/z/r")]);
    assert_eq!(closed_snap_refs(&input), vec![("refs/wuji/snap/z/r".to_string(), oid(B))]);
}

#[test]
fn an_odd_shaped_snap_ref_is_ignored() {
    let input = refs(&[
        (A, "refs/wuji/snap/z"),
        (A, "refs/wuji/snap/z/r/extra"),
        (A, "refs/wuji/snap//r"),
        (A, "refs/wuji/snap/z/"),
    ]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn a_non_snap_ref_is_ignored() {
    let input = refs(&[(A, "refs/heads/main"), (B, "refs/wuji/other/z/r")]);
    assert_eq!(closed_snap_refs(&input), Vec::<(String, Oid)>::new());
}

#[test]
fn input_order_is_kept() {
    let input = refs(&[
        (B, "refs/wuji/snap/z/b"),
        (A, "refs/heads/req/z/open"),
        (A, "refs/wuji/snap/z/open"),
        (A, "refs/wuji/snap/y/a"),
    ]);
    assert_eq!(
        closed_snap_refs(&input),
        vec![("refs/wuji/snap/z/b".to_string(), oid(B)), ("refs/wuji/snap/y/a".to_string(), oid(A))]
    );
}

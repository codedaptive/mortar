//! stale_replayed_refs: a replay-record ref whose zone is in the caller's zone list (exact match) is kept; one whose
//! zone is not is picked, every one when the list is empty; a zone may hold '/'; non-family names are left alone;
//! input order is kept.

use super::stale_replayed_refs::stale_replayed_refs;
use crate::test_ref_pairs::{picked, refs, strings as zones};

const A: &str = "0123456789abcdef0123456789abcdef01234567";
const B: &str = "fedcba9876543210fedcba9876543210fedcba98";
const C: &str = "1111111111111111111111111111111111111111";
const D: &str = "2222222222222222222222222222222222222222";

#[test]
fn a_listed_zones_ref_is_kept() {
    let input = refs(&[(A, "refs/wuji/replayed/red/s")]);
    assert_eq!(stale_replayed_refs(&input, &zones(&["blue", "red"])), picked(&[]));
}

#[test]
fn an_unlisted_zones_ref_is_picked() {
    let input = refs(&[(A, "refs/wuji/replayed/blue/s")]);
    assert_eq!(stale_replayed_refs(&input, &zones(&["red"])), picked(&[("refs/wuji/replayed/blue/s", A)]));
}

#[test]
fn an_empty_list_picks_every_family_ref() {
    let input = refs(&[(A, "refs/wuji/replayed/red/s"), (B, "refs/wuji/replayed/team/land/t")]);
    assert_eq!(
        stale_replayed_refs(&input, &[]),
        picked(&[("refs/wuji/replayed/red/s", A), ("refs/wuji/replayed/team/land/t", B)])
    );
}

#[test]
fn a_zone_with_a_slash_is_kept_only_by_its_whole_name() {
    let land = refs(&[(A, "refs/wuji/replayed/team/land/x")]);
    assert_eq!(stale_replayed_refs(&land, &zones(&["team/land"])), picked(&[]));
    assert_eq!(stale_replayed_refs(&land, &zones(&["team"])), picked(&[("refs/wuji/replayed/team/land/x", A)]));
    let team = refs(&[(B, "refs/wuji/replayed/team/y")]);
    assert_eq!(stale_replayed_refs(&team, &zones(&["team/land"])), picked(&[("refs/wuji/replayed/team/y", B)]));
}

#[test]
fn the_zone_matches_exactly() {
    let input = refs(&[(A, "refs/wuji/replayed/red/s")]);
    assert_eq!(stale_replayed_refs(&input, &zones(&["Red"])), picked(&[("refs/wuji/replayed/red/s", A)]));
}

#[test]
fn non_family_names_left_alone() {
    let input = refs(&[
        (A, "refs/wuji/snap/z/r"),
        (A, "refs/heads/main"),
        (A, "refs/heads/integration"),
        (A, "refs/heads/zone/z"),
        (A, "refs/wuji/replayed/onlyone"),
        (A, "refs/wuji/replayed//x"),
        (A, "refs/wuji/replayedx/z/s"),
        (A, "refs/wuji/replayed/z/"),
        (A, "refs/wuji/replayed/a//b/s"),
    ]);
    assert_eq!(stale_replayed_refs(&input, &[]), picked(&[]));
}

#[test]
fn input_order_kept() {
    let input = refs(&[
        (D, "refs/wuji/replayed/z/d"),
        (A, "refs/wuji/replayed/live/c"),
        (B, "refs/wuji/replayed/a/b/s"),
        (C, "refs/heads/main"),
        (A, "refs/wuji/replayed/y/t"),
    ]);
    assert_eq!(
        stale_replayed_refs(&input, &zones(&["live"])),
        picked(&[
            ("refs/wuji/replayed/z/d", D),
            ("refs/wuji/replayed/a/b/s", B),
            ("refs/wuji/replayed/y/t", A),
        ])
    );
}

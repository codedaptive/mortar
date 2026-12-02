//! read_squash: a squash land::squash_with_commit_hooks made reads back as the same Squash (requests in message
//! order, none for a zone without request commits), and reads a legacy Squash-Of trailer; a commit missing
//! Squash-Of, one with a malformed Mortar-Change-Id, and one with a mismatched request count are refused.

use crate::fixture::{made, oid, refs, Fixture, ACTOR, ZONE};
use land::{read_squash, squash_with_commit_hooks, SquashError};
use oplog::MORTAR_CHANGE_ID_KEY;

/// A well-formed change ID: 32 letters k..z.
const CHANGE_ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

/// A commit on base B with base B's tree and exactly `message`, written with plain git.
fn commit_with_message(fx: &Fixture, message: &str) -> String {
    let tree = fx.git(&["rev-parse", &format!("{}^{{tree}}", fx.base)]);
    fx.git(&["commit-tree", &tree, "-p", &fx.base, "-m", message])
}

#[test]
fn read_squash_reads_back_the_squash_that_squash_made() {
    let fx = Fixture::new();
    let z1 = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r2"));
    let z2 = fx.commit_on(&z1, &[("y", "y\n")], "add y", Some("r1"));
    let z3 = fx.commit_on(&z2, &[("x", "x\n")], "add x", Some("r2"));
    fx.set_branch("zone/land", &z3);
    let squash = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap());

    let read = read_squash(&fx.land_git(), &squash.commit).unwrap();

    assert_eq!(read.requests, vec!["r2".to_string(), "r1".to_string()]);
    assert_eq!(read.source, oid(&z3));
    assert_eq!(read, squash);
}

#[test]
fn a_squash_of_a_zone_with_no_request_commits_reads_no_requests() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", None);
    fx.set_branch("zone/land", &z);
    let squash = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap());

    let read = read_squash(&fx.land_git(), &squash.commit).unwrap();

    assert_eq!(read.requests, Vec::<String>::new());
    assert_eq!(read, squash);
}

#[test]
fn a_commit_with_legacy_squash_of_reads_its_source() {
    let fx = Fixture::new();
    let commit = commit_with_message(
        &fx,
        &format!("land: 0 requests\n\n{MORTAR_CHANGE_ID_KEY}: {CHANGE_ID}\n{}: {}\n", oplog::OLD_SQUASH_OF_KEY, fx.base),
    );

    let read = read_squash(&fx.land_git(), &oid(&commit)).unwrap();

    assert_eq!(read.source, oid(&fx.base));
    assert!(read.requests.is_empty());
    assert_eq!(read.change_id.as_str(), CHANGE_ID);
}

#[test]
fn a_commit_without_wuji_squash_of_is_refused_naming_it() {
    let fx = Fixture::new();
    let commit = commit_with_message(
        &fx,
        &format!("land: 0 requests\n\nMortar-Change-Id: {CHANGE_ID}\nMortar-Zone: land\n"),
    );

    let error = read_squash(&fx.land_git(), &oid(&commit)).unwrap_err();

    let SquashError::TrailerMissing { commit: named, trailer } = &error else {
        panic!("expected TrailerMissing, got {error:?}")
    };
    assert_eq!(named, &oid(&commit));
    assert_eq!(trailer, "Wuji-Squash-Of");
    let text = error.to_string();
    assert!(text.contains("Wuji-Squash-Of"), "{text}");
    assert!(text.contains("squash the zone again"), "{text}");
}

#[test]
fn a_malformed_change_id_is_refused_naming_the_commit_and_the_trailer() {
    let fx = Fixture::new();
    let commit = commit_with_message(
        &fx,
        &format!("land: 0 requests\n\nMortar-Change-Id: not-a-change-id\nWuji-Squash-Of: {}\n", fx.base),
    );

    let error = read_squash(&fx.land_git(), &oid(&commit)).unwrap_err();

    let SquashError::TrailerMalformed { commit: named, trailer, value } = &error else {
        panic!("expected TrailerMalformed, got {error:?}")
    };
    assert_eq!(named, &oid(&commit));
    assert_eq!(trailer, MORTAR_CHANGE_ID_KEY);
    assert_eq!(value, "not-a-change-id");
    let text = error.to_string();
    assert!(text.contains(MORTAR_CHANGE_ID_KEY), "{text}");
    assert!(text.contains("squash the zone again"), "{text}");
}

#[test]
fn request_lines_that_do_not_match_the_count_are_refused() {
    let fx = Fixture::new();
    let commit = commit_with_message(
        &fx,
        &format!("land: 2 requests\n\n- r1: x\n\nMortar-Change-Id: {CHANGE_ID}\nWuji-Squash-Of: {}\n", fx.base),
    );

    let error = read_squash(&fx.land_git(), &oid(&commit)).unwrap_err();

    let SquashError::RequestsMalformed { commit: named } = &error else {
        panic!("expected RequestsMalformed, got {error:?}")
    };
    assert_eq!(named, &oid(&commit));
}

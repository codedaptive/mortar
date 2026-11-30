//! The land calls that must see a shim run in a child (after_publish_in_child): the shim's folder is first on the
//! child's PATH only, so this process's PATH and the tests running beside it are left alone.

use super::child_git::child_git;
use super::in_child::in_child;
use super::write_outcome::write_outcome;
use crate::fixture::{refs, zone, Fixture, ACTOR};
use land::after_publish;
use std::path::Path;

/// after_publish(`published`, others=`others`, none with open requests) on the fixture repository, run in a child
/// whose PATH has the shim in `folder` first; the moves' Debug text.
pub fn after_publish_in_child(fx: &Fixture, folder: &Path, published: &str, others: &[&str]) -> String {
    let zones = [("MORTAR_TEST_ZONE", published.to_string()), ("MORTAR_TEST_OTHERS", others.join(","))];
    in_child(fx, folder, "shims::after_publish_in_child::after_publish_worker", &zones)
}

#[test]
#[ignore = "child entry point: after_publish under a PATH shim"]
fn after_publish_worker() {
    let var = |name| std::env::var(name).unwrap();
    let others: Vec<_> = var("MORTAR_TEST_OTHERS").split_terminator(',').map(|name| zone(name, vec![])).collect();
    let moves = after_publish(&child_git(), &refs(), &zone(&var("MORTAR_TEST_ZONE"), vec![]), &others, ACTOR);
    write_outcome(format!("{:?}", moves.unwrap()));
}

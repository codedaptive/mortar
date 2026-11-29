//! commit: a commit made with plain git.

use super::oid_out::oid_out;
use gitio::{Git, Oid};

/// A commit of `tree` on `parents` with `message`, made with the fixed identity and date.
pub fn commit(git: &Git, tree: &Oid, parents: &[Oid], message: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    parents.iter().for_each(|parent| args.extend(["-p", parent.as_str()]));
    oid_out(git, &args, message.as_bytes())
}

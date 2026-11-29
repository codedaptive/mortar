//! oid_out: the object id a plain git run prints, for commit and tree.

use super::plain;
use gitio::{Git, Oid};

/// The object id plain git prints for `args` run in `git`'s repository with `stdin`.
pub(super) fn oid_out(git: &Git, args: &[&str], stdin: &[u8]) -> Oid {
    Oid::parse(String::from_utf8(plain(&git.repo, args, stdin)).unwrap().trim_end()).unwrap()
}

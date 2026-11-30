//! Writes a commit of a tree on a parent, by raw git.

use super::oid::oid;
use super::support::Fixture;
use gitio::Oid;
use testkit::{raw_git, RawGitOpts};

/// A commit of `tree` on `parent` by raw git, with the repository's identity and git's clock.
pub(super) fn commit(f: &Fixture, tree: &Oid, parent: &Oid, message: &str) -> Oid {
    let opts = RawGitOpts { stdin: Some(message.as_bytes().to_vec()), ..RawGitOpts::default() };
    oid(&raw_git(&f.repo.path, &["commit-tree", tree.as_str(), "-p", parent.as_str()], &opts).stdout)
}

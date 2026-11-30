use super::git_oid;
use gitio::Oid;
use std::path::Path;

/// A fixture commit of `tree` with `parents` in order and `message` as given.
pub fn commit(repo: &Path, tree: &Oid, parents: &[Oid], message: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    for parent in parents { args.extend(["-p", parent.as_str()]); }
    git_oid(repo, &args, Some(message.as_bytes()))
}

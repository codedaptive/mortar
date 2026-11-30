use super::git_out;
use gitio::Oid;
use std::path::Path;

/// The object id a fixture git command prints.
pub fn git_oid(repo: &Path, args: &[&str], stdin: Option<&[u8]>) -> Oid {
    Oid::parse(std::str::from_utf8(&git_out(repo, args, stdin)).unwrap().trim_end()).unwrap()
}

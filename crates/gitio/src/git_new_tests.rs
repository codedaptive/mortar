use crate::Git;
use std::path::PathBuf;

#[test]
fn new_keeps_repo() {
    let git = Git::new("/tmp/repo");
    assert_eq!(git.repo, PathBuf::from("/tmp/repo"));
}

#[test]
fn new_takes_a_pathbuf() {
    let git = Git::new(PathBuf::from("relative/dir"));
    assert_eq!(git.repo, PathBuf::from("relative/dir"));
}

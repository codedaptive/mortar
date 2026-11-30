//! From<CommitPathsError>: the error comes back unchanged inside Paths.

use crate::{CommitPathsError, CommitPathsFailure};
use std::path::PathBuf;

#[test]
fn a_commit_paths_error_becomes_paths_with_the_same_error() {
    let failure = CommitPathsFailure::from(CommitPathsError::NotAdded { path: PathBuf::from("a/b.txt") });
    let CommitPathsFailure::Paths(CommitPathsError::NotAdded { path }) = failure else {
        panic!("expected Paths(NotAdded), got {failure:?}");
    };
    assert_eq!(path, PathBuf::from("a/b.txt"));
}

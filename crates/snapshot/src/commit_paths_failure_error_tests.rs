//! Error for CommitPathsFailure: it travels as a `dyn Error` and shows its Display text.

use crate::{CommitPathsError, CommitPathsFailure};
use std::path::PathBuf;

#[test]
fn a_commit_paths_failure_travels_as_a_dyn_error_with_its_text() {
    let error: Box<dyn std::error::Error> =
        Box::new(CommitPathsFailure::Paths(CommitPathsError::NotAdded { path: PathBuf::from("a/b.txt") }));
    assert_eq!(
        error.to_string(),
        "the path \"a/b.txt\" is on disk but git ignores it, so it is not in the folder's tree; no commit was written"
    );
}

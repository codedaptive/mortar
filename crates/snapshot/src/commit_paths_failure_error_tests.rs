//! Error for CommitPathsFailure: it coerces to a `Box<dyn Error>`, which only compiles while it
//! implements `std::error::Error`. Its Display text is checked per variant in
//! commit_paths_failure_display_tests.

use crate::{CommitPathsError, CommitPathsFailure};
use std::path::PathBuf;

#[test]
fn a_commit_paths_failure_travels_as_a_dyn_error() {
    let failure = CommitPathsFailure::Paths(CommitPathsError::NotAdded { path: PathBuf::from("a/b.txt") });
    let _error: Box<dyn std::error::Error> = Box::new(failure);
}

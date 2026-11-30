//! Error for CommitPathsFailure, so it can travel as a `dyn Error`. commit_paths_failure_error_tests covers it: it
//! travels as a `dyn Error` and shows the Display text.

use crate::CommitPathsFailure;

impl std::error::Error for CommitPathsFailure {}

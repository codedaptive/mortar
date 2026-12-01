//! Error for CommitPathsFailure, so it can travel as a `dyn Error`. commit_paths_failure_error_tests covers it: it
//! travels as a `dyn Error`. The Display text has its own tests, commit_paths_failure_display_tests.

use crate::CommitPathsFailure;

impl std::error::Error for CommitPathsFailure {}

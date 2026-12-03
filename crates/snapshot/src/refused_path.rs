//! RefusedPath: a changed path the save check refused, in SaveError::PathsRefused. A declaration only;
//! refused_paths_tests and save_error_display_tests build it, and tests/snapshot/save_rule_cases.rs reads it.

use std::path::PathBuf;

/// The refused path, from the folder's top, and why: "outside the request's paths" or "matches <pattern>".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedPath {
    pub path: PathBuf,
    pub why: String,
}

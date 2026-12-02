//! SavedPath: one entry of a save's saved list (SaveOutcome::saved). A declaration only; saved_list_tests and
//! refused_paths_tests build it, and tests/snapshot/save_rule_cases.rs reads it.

use crate::SavedChange;
use std::path::PathBuf;

/// A path, from the folder's top, whose entry differs between the saved tree and its parent's, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPath {
    pub path: PathBuf,
    pub change: SavedChange,
}

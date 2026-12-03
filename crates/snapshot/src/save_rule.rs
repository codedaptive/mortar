//! SaveRule: the paths and patterns a save checks the snapshot's changes against (SPEC-snapshot WO-snapshot-3, "The
//! save check"; SPEC-cli 02). A declaration only; refused_paths_tests builds it, and the integration tests in
//! tests/snapshot/save_rule_cases.rs pass it to save and save_from_snapshot.

use std::path::PathBuf;

/// What the caller allows a save to commit; the default is the empty rule, which refuses nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveRule {
    /// The request's paths, from the folder's top: a changed path not at or under one of them is refused as outside.
    /// Empty means the caller has no record to check against (a zone folder), and only the pattern check runs.
    pub allowed: Vec<PathBuf>,
    /// Paths named for this save: a changed path at or under one of them passes both checks.
    pub named: Vec<PathBuf>,
    /// The refuse patterns in order, read as .gitignore reads its lines (refusing_pattern): an added or modified path
    /// the last matching pattern refuses is refused; a deletion is never checked against them.
    pub refuse: Vec<String>,
}

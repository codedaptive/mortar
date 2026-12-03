//! SaveRule: the paths and patterns a save checks the snapshot's changes against (SPEC-snapshot WO-snapshot-3, "The
//! save check"; SPEC-cli 02). A declaration only; save_rule_tests.rs proves its default and equality,
//! refused_paths_tests builds it, and the integration tests in tests/snapshot/save_rule_cases.rs pass it to save and
//! save_from_snapshot.

use std::path::PathBuf;

/// What the caller allows a save to commit; the default is the empty rule, which refuses nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveRule {
    /// The request's paths, from the folder's top: a changed path not at or under one of them is refused as outside.
    /// Empty means the caller has no record to check against (a zone folder), and only the pattern check runs.
    pub allowed: Vec<PathBuf>,
    /// Paths named for this save: a changed path at or under one of them passes both checks.
    pub named: Vec<PathBuf>,
    /// The refuse patterns in order; the last matching pattern decides (refusing_pattern; SPEC-cli 01, `save_refuse`).
    /// Each pattern is matched against the whole path from the folder's top, and only a `**` standing alone between
    /// `/`s or the ends crosses folders (`**/x`, `dir/**`), so `*.pem` refuses `k.pem` at the top but not `src/k.pem`,
    /// while `**/*.pem` refuses both and `dir/**` refuses every path inside `dir`. This is not
    /// how .gitignore reads its lines. A `!` pattern that matches last lets the path through. Only added or modified
    /// paths are checked; a deletion is never checked against them.
    pub refuse: Vec<String>,
}

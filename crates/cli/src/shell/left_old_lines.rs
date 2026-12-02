//! The report lines naming each old-named file the rename's folder step left because a new-named one is beside it
//! (SPEC-oplog "The rename's move", step 1: the old one is left and named in the verb's report).
//! Unit tests: shell/left_old_lines_tests.

use std::path::PathBuf;

/// One line per path, in order: "left under its old name, beside a new-named one: <path>"; none for none.
pub(crate) fn left_old_lines(left_old: &[PathBuf]) -> Vec<String> {
    left_old.iter().map(|path| format!("left under its old name, beside a new-named one: {}", path.display())).collect()
}

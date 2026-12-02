//! at_or_under: whether a path is one of a list of paths or inside one, for the save check. Its tests are in
//! at_or_under_tests.rs.

use std::path::{Path, PathBuf};

/// True when `path` equals one of `roots` or lies under one, compared part by part (so `srcx/f` is not under
/// `src`); false for an empty list.
pub(crate) fn at_or_under(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path.starts_with(root))
}

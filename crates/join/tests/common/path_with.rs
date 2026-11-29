//! A PATH value with one directory put first, for a test child whose `git` is a shim.

use std::ffi::OsString;
use std::path::Path;

/// `dir` followed by this process's PATH entries, for a child's `PATH`.
pub fn path_with(dir: &Path) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&path)))
        .unwrap_or_else(|error| panic!("cannot put {} first on PATH: {error}", dir.display()))
}

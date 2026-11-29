//! A child's PATH with a shim folder in front; tests/path_shim.rs covers it.

use std::ffi::OsString;
use std::path::Path;

/// This process's PATH with `folder` as its first entry, for a child's environment. This
/// process's own PATH is not changed. Panics if `folder` holds the PATH separator.
pub fn path_with_first(folder: &Path) -> OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(folder.to_path_buf()).chain(std::env::split_paths(&path)))
        .unwrap_or_else(|error| panic!("cannot put {folder:?} first on PATH: {error}"))
}

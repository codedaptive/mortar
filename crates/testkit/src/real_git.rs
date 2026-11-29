//! Real git's absolute path for PATH shims; tests/path_shim.rs covers it.

use std::path::PathBuf;

/// The first `git` file on the absolute entries of this process's PATH, the way ccvcslib finds
/// its git. Call it from the test process, whose PATH carries no shim: it does not skip one.
/// Panics naming PATH when there is none.
pub fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("no git on the absolute entries of PATH {path:?}"))
}

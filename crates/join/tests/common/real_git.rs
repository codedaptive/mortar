//! Finds the real git executable the way ccvcslib does: the first on the absolute entries of PATH.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The first executable file named `git` among the absolute entries of this process's PATH.
/// Panics when there is none, since no test can run without real git.
pub fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|entry| entry.is_absolute())
        .map(|entry| entry.join("git"))
        .find(|candidate| {
            std::fs::metadata(candidate).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
        .unwrap_or_else(|| panic!("no executable `git` on the absolute entries of PATH {path:?}"))
}

//! move_aside: Renames a file into a temporary folder under the first free `ccwuji-uninstalled-<pid>-<n>.exe`.
//! Windows renames a running program's file where it will not delete it, so uninstall moves the placed binary
//! aside this way (SPEC-platforms, Install and uninstall on Windows).
//! No sibling test: it touches the disk. install/integration/move_aside.rs covers it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Renames `path` to `temp_dir/ccwuji-uninstalled-<pid>-<n>.exe` for the first `n` from 0 at which nothing exists
/// (a dangling link counts as something), and returns that path. A rename error is returned, and `path` is left
/// where it was.
pub fn move_aside(path: &Path, temp_dir: &Path, pid: u32) -> io::Result<PathBuf> {
    let mut n = 0u64;
    let to = loop {
        let candidate = temp_dir.join(format!("ccwuji-uninstalled-{pid}-{n}.exe"));
        if fs::symlink_metadata(&candidate).is_err() {
            break candidate;
        }
        n += 1;
    };
    fs::rename(path, &to)?;
    Ok(to)
}

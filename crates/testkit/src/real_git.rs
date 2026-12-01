//! Real git's absolute path for PATH shims; tests/path_shim.rs covers it.

use std::path::PathBuf;

/// Real git: `TESTKIT_REAL_GIT` when it is set and non-empty, else the first git file on the
/// absolute entries of this process's PATH, the way ccvcslib finds its git. The file is `git`
/// plus the platform's executable suffix: `git` on Unix, `git.exe` on Windows. A child started by
/// `test_child` gets its parent's real git through `TESTKIT_REAL_GIT`, so a shim first on the
/// child's PATH is not picked. Panics naming PATH when neither gives a git.
pub fn real_git() -> PathBuf {
    if let Some(git) = std::env::var_os("TESTKIT_REAL_GIT").filter(|git| !git.is_empty()) {
        return PathBuf::from(git);
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(format!("git{}", std::env::consts::EXE_SUFFIX)))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("no git on the absolute entries of PATH {path:?}"))
}

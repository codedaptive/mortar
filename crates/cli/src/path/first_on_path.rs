//! first_on_path: the program a shell would run for a bare name, found the way the shell looks it up (`ccwuji
//! guard install` asks which `ccwuji` comes first), over path_entries' reading of PATH. The current directory is
//! passed in, so tests never change the process's shared one. On unix the name is tried as given and must carry an
//! execute bit; on Windows it is tried with PATHEXT's extensions (pathext_candidates) and any regular file counts.
//! No sibling test: its job is reading files. path_entries_tests cover the reading of PATH (unset, empty,
//! empty and relative entries), pathext_candidates_tests the Windows names. Its unix real-file cases (order, execute
//! bits, symlinks, directories, missing dirs, the cwd for empty entries) are covered by the integration tests
//! crates/cli/tests/guard_runs/guard_path.rs through `ccwuji guard install`.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use super::path_entries;

/// The first match over path_entries(`path`, `cwd`) (an unset PATH, None, searching nothing), entry by entry in
/// order, following symlinks. On unix the match is `<entry>/<name>` as a regular file with any execute bit set. On
/// Windows it is the first of `<entry>/<candidate>`, for each candidate from pathext_candidates(`name`, the PATHEXT
/// variable) in order, that is a regular file. The path is returned as the entry names it, not canonicalized: the
/// caller canonicalizes when it compares. Missing dirs, dangling links, directories and (on unix) non-executables
/// are skipped.
pub fn first_on_path(name: &str, path: Option<&OsStr>, cwd: &Path) -> Option<PathBuf> {
    path_entries(path, cwd).into_iter().find_map(|entry| found_in(&entry, name))
}

// Unix: the name is tried as given and needs an execute bit, which Windows does not have.
#[cfg(unix)]
fn found_in(entry: &Path, name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let candidate = entry.join(name);
    fs::metadata(&candidate)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .then_some(candidate)
}

// Windows: no exec bit, and a bare name is found through PATHEXT's extensions (SPEC-platforms On Windows 5).
#[cfg(windows)]
fn found_in(entry: &Path, name: &str) -> Option<PathBuf> {
    use super::pathext_candidates;
    pathext_candidates(name, std::env::var_os("PATHEXT").as_deref())
        .into_iter()
        .map(|candidate| entry.join(candidate))
        .find(|candidate| fs::metadata(candidate).is_ok_and(|meta| meta.is_file()))
}

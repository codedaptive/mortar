//! The call count of a write_git_path_verb_kill_shim. No unit test: it reads a real file;
//! tests/read_git_path_verb_kill_count.rs covers it.

use std::fs;
use std::io;
use std::path::Path;

/// How many calls of its verb the write_git_path_verb_kill_shim written into `folder` has counted:
/// 0 when just written, `nth` once it has killed the worker. Calls of other verbs are never
/// counted. An error reading the counter (no shim was written into `folder`) is returned as is.
pub fn read_git_path_verb_kill_count(folder: &Path) -> io::Result<usize> {
    Ok(fs::read_to_string(folder.join("git-path-verb-kill-shim.count"))?.lines().count())
}

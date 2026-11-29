use super::real_git;
use std::path::Path;
use std::process::Command;

/// A child running the ignored test `entry` with a `git` shim first on its PATH.
/// The shim, `dir/git` running `script`, answers every `git` the child (and gitio inside it) runs; the script must
/// exec "$REAL_GIT", never `git`, which would find the shim again.
pub fn shim_child(entry: &str, dir: &Path, script: &[u8]) -> Command {
    std::fs::create_dir_all(dir).unwrap();
    testkit::write_git_shim(&dir.join("git"), script).unwrap();
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(std::iter::once(dir.to_owned()).chain(std::env::split_paths(&inherited))).unwrap();
    let mut child = testkit::test_child(entry).unwrap();
    child.env("PATH", path).env("REAL_GIT", real_git());
    child
}

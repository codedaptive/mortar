use std::path::Path;
use std::process::Command;

/// A child running the ignored test `entry` with a `git` shim first on its PATH.
/// The shim, `dir/git` running testkit's preamble and then `body`, answers every `git` the child (and gitio inside it)
/// runs; the body must exec "$real_git", never `git`, which would find the shim again.
pub fn shim_child(entry: &str, dir: &Path, body: &[u8]) -> Command {
    std::fs::create_dir_all(dir).unwrap();
    testkit::write_git_path_shim(dir, body).unwrap();
    let mut child = testkit::test_child(entry).unwrap();
    child.env("PATH", testkit::path_with_first(dir));
    child
}

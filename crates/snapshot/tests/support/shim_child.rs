use super::Fixture;
use std::ffi::OsString;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use testkit::{path_with_first, test_child, write_git_path_shim};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Runs the ignored test `entry` in a child of this test binary with a `git` shim first on its PATH (via
/// `path_with_first`), so code that finds git once per process finds the shim. The shim is testkit's
/// `write_git_path_shim` with `body`; its preamble gives `$real_git` and `has_arg`. This process's PATH is never
/// changed. Returns what the child wrote with `write_child_outcome`.
pub fn shim_child(f: &Fixture, body: &[u8], entry: &str, env: &[(&str, OsString)]) -> String {
    let dir = f.common.join(format!("shim-child-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&dir).unwrap();
    write_git_path_shim(&dir, body).unwrap();
    let outcome = dir.join("outcome");
    let output = test_child(entry).unwrap()
        .env("PATH", path_with_first(&dir))
        .env("MORTAR_CHILD_REPO", &f.repo.path)
        .env("MORTAR_CHILD_OUTCOME", &outcome)
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output().unwrap();
    assert!(output.status.success(), "child {entry} failed: {}\nstdout:\n{}\nstderr:\n{}",
        output.status, String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    fs::read_to_string(&outcome).unwrap_or_else(|e| panic!("child {entry} wrote no outcome at {outcome:?}: {e}"))
}

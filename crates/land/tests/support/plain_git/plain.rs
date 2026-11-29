//! plain: one plain git run with the fixtures' environment.

// plain calls git_env through the folder's re-export, so the re-export counts as used in a target that never names
// git_env.
use super::git_env;
use super::git_env::DATE;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs plain git in `path` with git_env(DATE) and `stdin`; its stdout. Panics when git fails.
pub fn plain(path: &Path, args: &[&str], stdin: &[u8]) -> Vec<u8> {
    let mut command = Command::new("git");
    command.arg("-C").arg(path).args(args).envs(git_env(DATE));
    // The fixture must target this repository even when the test runs inside a git hook.
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_OBJECT_DIRECTORY"] {
        command.env_remove(name);
    }
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    output.stdout
}

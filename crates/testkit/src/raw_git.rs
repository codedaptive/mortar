//! raw_git runs a real git; tests/raw_git.rs covers its output and its panic on a failed run.

use crate::{raw_git_output, RawGitOpts};
use std::ffi::OsStr;
use std::path::Path;
use std::process::Output;

/// Runs git as raw_git_output does and returns its status, stdout and stderr on exit 0; panics naming the args, the
/// exit status, stdout and stderr when git exits non-zero.
pub fn raw_git<S: AsRef<OsStr>>(repo: &Path, args: &[S], opts: &RawGitOpts) -> Output {
    let output = raw_git_output(repo, args, opts);
    if !output.status.success() {
        let shown: Vec<_> = args.iter().map(|arg| arg.as_ref().to_string_lossy().into_owned()).collect();
        panic!(
            "git {shown:?} failed: {}\nstdout: {}\nstderr: {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    output
}

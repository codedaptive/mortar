//! raw_git_output runs a real git; tests/raw_git.rs covers its exit status, stdout and stderr.

use crate::RawGitOpts;
use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::thread;

/// Variables inherited from the caller that change what git does: hook variables that point git at another
/// repository when a test runs inside a git hook, and pathspec variables that change how git reads paths.
const INHERITED_GIT_VARIABLES: [&str; 10] = [
    "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
    "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_LITERAL_PATHSPECS", "GIT_GLOB_PATHSPECS", "GIT_NOGLOB_PATHSPECS", "GIT_ICASE_PATHSPECS",
];

/// Runs `git -C <opts.cwd or repo> <args>` with the inherited git variables removed, `LC_ALL=C`,
/// `GIT_TERMINAL_PROMPT=0` and `GIT_OPTIONAL_LOCKS=0`, then `opts.env`. The git it runs is `real_git()`, resolved in
/// this process: a PATH in `opts.env` reaches git's own children but never picks the git that runs.
/// Returns the output whatever the exit code; panics only when git cannot be started or waited on.
pub fn raw_git_output<S: AsRef<OsStr>>(repo: &Path, args: &[S], opts: &RawGitOpts) -> Output {
    let mut command = Command::new(crate::real_git());
    command.arg("-C").arg(opts.cwd.as_deref().unwrap_or(repo)).args(args);
    for name in INHERITED_GIT_VARIABLES {
        command.env_remove(name);
    }
    command.env("LC_ALL", "C").env("GIT_TERMINAL_PROMPT", "0").env("GIT_OPTIONAL_LOCKS", "0");
    command.envs(opts.env.iter().map(|(name, value)| (name, value)));
    command
        .stdin(if opts.stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let shown = || args.iter().map(|arg| arg.as_ref().to_string_lossy().into_owned()).collect::<Vec<_>>();
    let mut child = command
        .spawn()
        .unwrap_or_else(|error| panic!("git {:?} could not start: {error}", shown()));
    // Stdin is fed on its own thread while the output is drained, so a large stdin cannot fill both pipes.
    let feeder = child.stdin.take().zip(opts.stdin.clone()).map(|(mut pipe, bytes)| {
        // A git that exits without reading all of stdin breaks the pipe; its exit status reports that run.
        thread::spawn(move || drop(pipe.write_all(&bytes)))
    });
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| panic!("git {:?} could not be waited on: {error}", shown()));
    if let Some(feeder) = feeder {
        drop(feeder.join());
    }
    output
}

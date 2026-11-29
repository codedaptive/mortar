use super::real_git;
use gitio::Git;
use std::io::Write;
use std::process::{Command, Output, Stdio};

/// Runs real git in `git.repo` directly, not through gitio, with `stdin` as its input, and returns the output
/// whatever the exit status, so a caller can assert a failure.
pub fn run_with_input(git: &Git, args: &[&str], stdin: &[u8]) -> Output {
    let mut command = Command::new(real_git());
    command.arg("-C").arg(&git.repo).args(args)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        // An observation such as `git status` must not refresh and rewrite the index a test compares byte for byte.
        .env("GIT_OPTIONAL_LOCKS", "0")
        // The test's own git runs must not read the developer's config (hooks path, signing, excludes), which would
        // change the commits and the files they stage.
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        // Fixed identity and dates keep fixture commit ids the same on every run, and let a test commit in a repo
        // that has no identity config of its own.
        .env("GIT_AUTHOR_NAME", "Fixture Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.invalid")
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00 +0000")
        .env("GIT_COMMITTER_NAME", "Fixture Committer")
        .env("GIT_COMMITTER_EMAIL", "committer@example.invalid")
        .env("GIT_COMMITTER_DATE", "2000-01-02T00:00:00 +0000");
    // A hook or a caller's shell may set these; each would point git at another repository, index or pathspec mode.
    for name in [
        "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX", "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES", "GIT_LITERAL_PATHSPECS", "GIT_GLOB_PATHSPECS", "GIT_NOGLOB_PATHSPECS",
        "GIT_ICASE_PATHSPECS",
    ] {
        command.env_remove(name);
    }
    let mut child = command.spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let stdin = stdin.to_vec();
    // Written from its own thread so git filling its stdout pipe before reading all its input cannot deadlock.
    let writer = std::thread::spawn(move || input.write_all(&stdin));
    let output = child.wait_with_output().unwrap();
    // A git that exits before reading all its input breaks the pipe; its output is still the answer.
    let _ = writer.join().unwrap();
    output
}

use gitio::Git;
use std::process::Output;
use testkit::{raw_git_output, RawGitOpts};

/// Runs the `git` that PATH finds in `git.repo` directly, not through gitio (this process's PATH has no shim, so
/// that is the real git), with `stdin` as its input and the variables of `ENV`, and returns the output whatever
/// the exit status, so a caller can assert a failure. testkit removes the hook variables and sets `LC_ALL` and
/// `GIT_TERMINAL_PROMPT`; the user's and system config are shut out by the Makefile's exported `GIT_CONFIG_GLOBAL`
/// and `GIT_CONFIG_NOSYSTEM`.
pub fn run_with_input(git: &Git, args: &[&str], stdin: &[u8]) -> Output {
    let env = ENV.iter().map(|(name, value)| (name.into(), value.into())).collect();
    raw_git_output(&git.repo, args, &RawGitOpts { stdin: Some(stdin.to_vec()), env, ..Default::default() })
}

const ENV: [(&str, &str); 11] = [
    // An observation such as `git status` must not refresh and rewrite the index a test compares byte for byte.
    ("GIT_OPTIONAL_LOCKS", "0"),
    // Fixed identity and dates for the commits these helper runs make, so their ids are the same on every run.
    ("GIT_AUTHOR_NAME", "Fixture Author"),
    ("GIT_AUTHOR_EMAIL", "author@example.invalid"),
    ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00 +0000"),
    ("GIT_COMMITTER_NAME", "Fixture Committer"),
    ("GIT_COMMITTER_EMAIL", "committer@example.invalid"),
    ("GIT_COMMITTER_DATE", "2000-01-02T00:00:00 +0000"),
    // A caller's shell may set these to change how pathspecs match; git reads "0" as off.
    ("GIT_LITERAL_PATHSPECS", "0"),
    ("GIT_GLOB_PATHSPECS", "0"),
    ("GIT_NOGLOB_PATHSPECS", "0"),
    ("GIT_ICASE_PATHSPECS", "0"),
];

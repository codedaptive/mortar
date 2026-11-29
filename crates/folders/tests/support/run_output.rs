//! run_output: runs git in a fixture's throwaway repository with the fixture's own environment.
//! The fixture's own git calls (`run` and this helper) are plain git, not gitio, so the code under test is never its
//! own setup. The environment is set here on the child only: inherited hook variables are dropped so git targets the
//! fixture, and the identity and dates are fixed so fixture commits get the same ids on every run.
use gitio::Git;
use std::process::{Command, Output};

/// `git -C <git.repo> <args>` from PATH; returns the output whatever the exit status.
pub fn run_output(git: &Git, args: &[&str]) -> Output {
    let mut command = Command::new("git");
    command.arg("-C").arg(&git.repo).args(args);
    for name in [
        "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX",
        "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ] {
        command.env_remove(name);
    }
    command
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Folder Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00 +0000")
        .env("GIT_COMMITTER_NAME", "Folder Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_DATE", "2000-01-02T00:00:00 +0000")
        .output()
        .unwrap()
}

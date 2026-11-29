//! run_output: runs git in a fixture's throwaway repository through testkit's raw_git_output.
//! The fixture's own git calls (`run` and this helper) are plain git, not gitio, so the code under test is never its
//! own setup. The author and committer dates are fixed here, and the identity comes from the TestRepo's config, so
//! fixture commits get the same ids on every run.
use gitio::Git;
use std::process::Output;
use testkit::RawGitOpts;

/// `git -C <git.repo> <args>` from PATH with the fixed dates; returns the output whatever the exit status.
pub fn run_output(git: &Git, args: &[&str]) -> Output {
    let opts = RawGitOpts {
        env: vec![
            ("GIT_AUTHOR_DATE".into(), "2000-01-01T00:00:00 +0000".into()),
            ("GIT_COMMITTER_DATE".into(), "2000-01-02T00:00:00 +0000".into()),
        ],
        ..Default::default()
    };
    testkit::raw_git_output(&git.repo, args, &opts)
}

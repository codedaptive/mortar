//! plain: one plain git run with the fixtures' identity and date.

// plain calls git_env through the folder's re-export, so the re-export counts as used in a target that never names
// git_env.
use super::git_env;
use super::git_env::DATE;
use std::path::Path;
use testkit::{raw_git, RawGitOpts};

/// Runs plain git in `path` through testkit::raw_git with git_env(DATE) and `stdin`; its stdout. Panics when git
/// fails.
pub fn plain(path: &Path, args: &[&str], stdin: &[u8]) -> Vec<u8> {
    raw_git(path, args, &RawGitOpts { stdin: Some(stdin.to_vec()), env: git_env(DATE), ..Default::default() }).stdout
}

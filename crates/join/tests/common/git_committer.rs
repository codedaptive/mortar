//! The committer identity git itself picks, read with testkit's raw git.

use std::path::Path;
use testkit::{raw_git, RawGitOpts};

/// The committer git uses for a commit whose committer the caller leaves to git, in this repository and
/// environment, as "Name <email>" (git's `GIT_COMMITTER_IDENT` without its date). Only raw_git's own variables are
/// set, so an identity variable the test process exports wins over the repository config exactly as it does for
/// join's own commits.
pub fn git_committer(repo: &Path) -> String {
    let output = raw_git(repo, &["var", "GIT_COMMITTER_IDENT"], &RawGitOpts::default());
    let ident = String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("committer ident is not UTF-8: {error}"));
    let end = ident.rfind('>').unwrap_or_else(|| panic!("committer ident without an email: {ident:?}"));
    ident[..=end].to_string()
}

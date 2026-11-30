//! Runs raw git in the fixture's repository and returns its stdout.

use super::support::Fixture;
use testkit::{raw_git, RawGitOpts};

/// Raw git's stdout for `args` in the fixture's repository.
pub(super) fn git_out(f: &Fixture, args: &[&str]) -> Vec<u8> {
    raw_git(&f.repo.path, args, &RawGitOpts::default()).stdout
}

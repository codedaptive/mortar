use super::Prepared;
use std::{path::Path, process::Command};

impl Prepared {
    /// A child running the ignored `entry` on this fixture's repository with `first` first on its PATH.
    pub fn child(&self, entry: &str, first: &Path) -> Command {
        let mut child = testkit::test_child(entry).unwrap();
        child.env_clear().env("PATH", testkit::path_with_first(first)).env("TESTKIT_REAL_GIT", testkit::real_git())
            .env("HOME", &self.f.git.repo).env("TMPDIR", &self.f.git.repo)
            .env("RIT_REPO", &self.f.git.repo).env("RIT_COMMON", &self.f.common);
        child
    }
}

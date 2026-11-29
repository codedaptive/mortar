//! Sets a test repository's commit identity in its own config, with the fixture's own git.

use super::real_git;
use std::path::Path;
use std::process::Command;

/// Writes `user.name`, `user.email` and `commit.gpgSign false` into `repo`'s config, for commits
/// whose author and committer the caller leaves to git: no per-call identity environment reaches
/// git any more. Turning signing off keeps a user's global signing setting out of test commits.
pub fn set_repo_identity(repo: &Path, name: &str, email: &str) {
    for (key, value) in [("user.name", name), ("user.email", email), ("commit.gpgSign", "false")] {
        let output = Command::new(real_git())
            .arg("-C").arg(repo).args(["config", key, value])
            .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap_or_else(|error| panic!("run git config {key}: {error}"));
        assert!(output.status.success(), "git config {key} in {}: {}", repo.display(),
            String::from_utf8_lossy(&output.stderr));
    }
}

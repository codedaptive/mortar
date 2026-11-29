//! The committer identity git itself picks, read with the fixture's own git.

use super::real_git;
use std::path::Path;
use std::process::Command;

/// The committer git uses for a commit whose committer the caller leaves to git, in this repository and
/// environment, as "Name <email>" (git's `GIT_COMMITTER_IDENT` without its date). The environment is inherited
/// unchanged, as gitio's git gets it, so an identity variable the caller exports wins over the repository config
/// exactly as it does for join's own commits.
pub fn git_committer(repo: &Path) -> String {
    let output = Command::new(real_git()).arg("-C").arg(repo).args(["var", "GIT_COMMITTER_IDENT"]).output()
        .unwrap_or_else(|error| panic!("run git var GIT_COMMITTER_IDENT: {error}"));
    assert!(output.status.success(), "git var GIT_COMMITTER_IDENT in {}: {}", repo.display(),
        String::from_utf8_lossy(&output.stderr));
    let ident = String::from_utf8(output.stdout).unwrap_or_else(|error| panic!("committer ident is not UTF-8: {error}"));
    let end = ident.rfind('>').unwrap_or_else(|| panic!("committer ident without an email: {ident:?}"));
    ident[..=end].to_string()
}

//! set_identity: the commit identity in the own config of a repository not made by TestRepo::new (a `git init` or a
//! clone), so commits made there by git or gitio need no identity variables.
use std::path::Path;
use testkit::{raw_git, RawGitOpts};

pub fn set_identity(repo: &Path) {
    raw_git(repo, &["config", "user.name", "Mortar Test"], &RawGitOpts::default());
    raw_git(repo, &["config", "user.email", "mortar-test@example.invalid"], &RawGitOpts::default());
}

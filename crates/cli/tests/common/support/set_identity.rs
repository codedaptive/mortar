//! set_identity: the commit identity in a repository's own config, so commits made there by git or gitio need no
//! identity variables.
use super::{git_output, stdout_ok};
use std::path::Path;

pub fn set_identity(repo: &Path) {
    stdout_ok(git_output(repo, &["config", "user.name", "Mortar Test"], None, None));
    stdout_ok(git_output(repo, &["config", "user.email", "mortar-test@example.invalid"], None, None));
}

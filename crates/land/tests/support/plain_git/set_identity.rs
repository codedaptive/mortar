//! set_identity: the fixtures' identity written into a repository's config.

use super::git_env::{EMAIL, NAME};
use super::plain::plain;
use std::path::Path;

/// Writes NAME and EMAIL as the repository at `path`'s user, for land's own commits when the environment names no
/// identity; the repo-local config also overrides a user's commit.gpgsign.
pub fn set_identity(path: &Path) {
    for (key, value) in [("user.name", NAME), ("user.email", EMAIL), ("commit.gpgsign", "false")] {
        plain(path, &["config", key, value], &[]);
    }
}

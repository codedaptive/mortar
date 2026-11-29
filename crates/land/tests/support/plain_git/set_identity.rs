//! set_identity: the fixtures' repository config that testkit's TestRepo does not write.

use super::plain::plain;
use std::path::Path;

/// Sets commit.gpgsign=false in the repository at `path`, so land's own commits there are never signed. The identity
/// for those commits is the one TestRepo::new writes into the repository's config.
pub fn set_identity(path: &Path) {
    plain(path, &["config", "commit.gpgsign", "false"], &[]);
}

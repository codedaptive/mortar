//! Where the config lives.

use std::path::{Path, PathBuf};

/// `<common>/wuji/config.json`, `common` being the repository's git common dir, so every worktree reads
/// the same file.
pub fn config_path(common: &Path) -> PathBuf {
    common.join("wuji").join("config.json")
}

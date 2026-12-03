//! Where the needs log lives inside a repository's git common dir.
//! No unit test: one join; covered by tests/folders/need.rs, which reads the file at this path.

use std::path::{Path, PathBuf};

/// `<common>/wuji/needs.jsonl`.
pub(crate) fn needs_path(common: &Path) -> PathBuf {
    common.join("wuji").join("needs.jsonl")
}

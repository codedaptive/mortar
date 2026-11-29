//! decide_hooks_path: whether core.hooksPath names one hooks folder every worktree shares.

use std::path::{Path, PathBuf};

use super::HooksPathError;

/// Decides from core.hooksPath as written in the config (None: the key is unset), without expanding it. Unset means
/// git's default hooks folder in the common dir; an absolute path, a value git expands to a home folder (starting
/// with `~`: `~`, `~/` and `~user/`) and one git expands under its install prefix (starting with `%(prefix)/`) each
/// name one folder. Each of those is shared by every worktree, so one install guards them all. Any other value, the
/// empty one and `%(prefix)` without its slash included, git resolves against each worktree's own top, so it is
/// refused as Relative naming the value.
pub(crate) fn decide_hooks_path(value: Option<&str>) -> Result<(), HooksPathError> {
    let Some(value) = value else { return Ok(()) };
    if Path::new(value).is_absolute() || value.starts_with('~') || value.starts_with("%(prefix)/") {
        return Ok(());
    }
    Err(HooksPathError::Relative { value: PathBuf::from(value) })
}

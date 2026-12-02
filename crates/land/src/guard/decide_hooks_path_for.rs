//! decide_hooks_path_for: whether core.hooksPath names one hooks folder every worktree shares, under the Unix or the
//! Windows rule.

use std::path::PathBuf;

use super::HooksPathError;

/// Decides from core.hooksPath as written in the config (None: the key is unset), without expanding it, under the
/// Windows rule when `windows` is set and the Unix rule otherwise. Unset means git's default hooks folder in the
/// common dir; an absolute path, a value git expands to a home folder (starting with `~`: `~`, `~/` and `~user/`) and
/// one git expands under its install prefix (starting with `%(prefix)/`) each name one folder. Each of those is
/// shared by every worktree, so one install guards them all. Any other value, the empty one and `%(prefix)` without
/// its slash included, git resolves against each worktree's own top, so it is refused as Relative naming the value.
///
/// Absolute on Unix: starts with `/`. Absolute on Windows: starts with `/` or `\` (git reads it as one folder, the
/// top of the current drive or under Git for Windows' install; UNC `\\server\share` and `\\?\` forms start so too),
/// or is a drive letter, `:`, then `/` or `\` (`C:\x`, `C:/x`). A drive-relative value such as `C:x` is refused.
/// Judged on the text alone, not with Path::is_absolute, so the answer does not depend on the host running it.
pub(crate) fn decide_hooks_path_for(value: Option<&str>, windows: bool) -> Result<(), HooksPathError> {
    let Some(value) = value else { return Ok(()) };
    let absolute = if windows { windows_absolute(value) } else { value.starts_with('/') };
    if absolute || value.starts_with('~') || value.starts_with("%(prefix)/") {
        return Ok(());
    }
    Err(HooksPathError::Relative { value: PathBuf::from(value) })
}

/// The Windows absolute forms: `/` or `\` first, or an ASCII drive letter, `:`, then `/` or `\`.
fn windows_absolute(value: &str) -> bool {
    match value.as_bytes() {
        [b'/' | b'\\', ..] => true,
        [drive, b':', b'/' | b'\\', ..] => drive.is_ascii_alphabetic(),
        _ => false,
    }
}

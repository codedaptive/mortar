//! strip_verbatim_prefix: the plain form of a Windows verbatim path; strip_verbatim_prefix_tests covers it.

use std::path::{Path, PathBuf};

/// `path` without the `\\?\` verbatim prefix `fs::canonicalize` puts on Windows paths: `\\?\C:\x` becomes `C:\x`
/// and `\\?\UNC\server\share\x` becomes `\\server\share\x`. The plain form compares equal as a Path (by component)
/// to git's answer for the same folder, which Git for Windows prints with forward slashes (`C:/x`,
/// `//server/share/x`). Any other path, a verbatim volume path such as `\\?\Volume{...}\x` included (it has no
/// plain form), comes back unchanged.
/// Works on the string, so it gives the same answer on every OS.
pub fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let Some(text) = path.to_str() else { return path.to_path_buf() };
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{unc}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) if is_drive_root(rest) => PathBuf::from(rest),
        _ => path.to_path_buf(),
    }
}

/// True when `text` starts with a drive letter, a colon and a backslash (`C:\`).
fn is_drive_root(text: &str) -> bool {
    matches!(text.as_bytes(), [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic())
}

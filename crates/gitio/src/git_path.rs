//! git_path: the form of a canonical path that git accepts as an argument.

use crate::strip_verbatim::strip_verbatim;
use std::path::{Path, PathBuf};

/// The path git can use. On Windows `canonicalize` answers verbatim paths, which git refuses ("cannot mkdir
/// \\?\C:\...: Invalid argument"), so a verbatim drive path `\\?\C:\x` becomes `C:\x` and a verbatim UNC path
/// `\\?\UNC\server\share\x` becomes `\\server\share\x` (strip_verbatim). Every other path, including one that is not
/// valid UTF-8, comes back unchanged. On other platforms it is the identity.
pub fn git_path(path: &Path) -> PathBuf {
    match path.to_str().filter(|_| cfg!(windows)).and_then(strip_verbatim) {
        Some(text) => PathBuf::from(text),
        None => path.to_path_buf(),
    }
}

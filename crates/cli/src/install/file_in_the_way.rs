//! file_in_the_way: Whatever stands where a folder or one of its parents must be made, if it is not a folder.

use std::path::{Path, PathBuf};

/// Walking up from `dir` itself, the first path where something stands (`kind` answers Some: Some(true) for a
/// folder, Some(false) for anything else); that path when it is not a folder, else None. None too when nothing
/// stands anywhere. `kind` is the caller's reading of the disk, so the answer depends on no io error kind, which
/// differs between platforms (a missing parent under a file is ENOTDIR on Unix, not found on Windows).
pub fn file_in_the_way(dir: &Path, kind: &dyn Fn(&Path) -> Option<bool>) -> Option<PathBuf> {
    dir.ancestors()
        .filter(|path| !path.as_os_str().is_empty())
        .find_map(|path| kind(path).map(|is_folder| (path, is_folder)))
        .and_then(|(path, is_folder)| (!is_folder).then(|| path.to_path_buf()))
}

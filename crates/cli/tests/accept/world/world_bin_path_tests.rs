use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::world_bin_path;

#[test]
fn the_folder_of_ccwuji_comes_first() {
    let path = world_bin_path(Path::new("/build/debug/ccwuji"), OsStr::new("/usr/bin")).expect("plain folders");
    let entries: Vec<PathBuf> = std::env::split_paths(&path).collect();
    assert_eq!(entries, vec![PathBuf::from("/build/debug"), PathBuf::from("/usr/bin")]);
}

#[test]
fn the_drive_path_is_kept_after_the_build_folder() {
    // The platform's PATH list separator: `;` on Windows, `:` elsewhere.
    let sep = if cfg!(windows) { ";" } else { ":" };
    let drive = ["/usr/local/bin", "/bin"].join(sep);
    let path = world_bin_path(Path::new("/build/debug/ccwuji"), OsStr::new(&drive)).expect("plain folders");
    assert_eq!(path, ["/build/debug", "/usr/local/bin", "/bin"].join(sep).as_str());
}

#[test]
fn a_ccwuji_with_no_folder_is_an_error() {
    assert!(world_bin_path(Path::new("/"), OsStr::new("/bin")).is_err());
}

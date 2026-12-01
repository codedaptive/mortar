use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::world_bin_path;

#[test]
fn the_folder_of_mr_comes_first() {
    let path = world_bin_path(Path::new("/build/debug/mr"), Path::new("/build/debug/mortar"), OsStr::new("/usr/bin"))
        .expect("both built files in one folder");
    assert_eq!(std::env::split_paths(&path).next(), Some(PathBuf::from("/build/debug")));
}

#[test]
fn the_drive_path_is_kept_after_the_build_folder() {
    let (mr, mortar) = (Path::new("/build/debug/mr"), Path::new("/build/debug/mortar"));
    // The platform's PATH list separator: `;` on Windows, `:` elsewhere.
    let sep = if cfg!(windows) { ";" } else { ":" };
    let drive = ["/usr/local/bin", "/bin"].join(sep);
    let path = world_bin_path(mr, mortar, OsStr::new(&drive)).expect("both built files in one folder");
    assert_eq!(path, ["/build/debug", "/usr/local/bin", "/bin"].join(sep).as_str());
}

#[test]
fn a_mortar_in_another_folder_is_an_error() {
    let mr = Path::new("/build/debug/mr");
    assert!(world_bin_path(mr, Path::new("/elsewhere/mortar"), OsStr::new("/bin")).is_err());
    assert!(world_bin_path(mr, Path::new("/build/debug/deps/mortar"), OsStr::new("/bin")).is_err());
}

//! user_dir: an absolute XDG folder wins; else the home folder's relative path; else None.

use std::ffi::OsStr;
use std::path::PathBuf;

use super::user_dir;

fn os(text: &str) -> Option<&OsStr> {
    Some(OsStr::new(text))
}

/// `<root>/<parts...>`, absolute on this platform: a path needs a drive to be absolute on Windows.
fn absolute(parts: &[&str]) -> PathBuf {
    let root = if cfg!(windows) { r"C:\" } else { "/" };
    parts.iter().fold(PathBuf::from(root), |path, part| path.join(part))
}

#[test]
fn an_absolute_xdg_wins() {
    let state = absolute(&["x", "state"]);
    assert_eq!(
        user_dir(Some(state.as_os_str()), os("/home/u"), ".local/state"),
        Some(absolute(&["x", "state", "mortar"]))
    );
    let config = absolute(&["x", "config"]);
    assert_eq!(user_dir(Some(config.as_os_str()), None, ".config"), Some(absolute(&["x", "config", "mortar"])));
}

#[test]
fn a_relative_or_empty_xdg_falls_back_to_home() {
    assert_eq!(user_dir(os("rel/state"), os("/home/u"), ".local/state"), Some(PathBuf::from("/home/u/.local/state/mortar")));
    assert_eq!(user_dir(os(""), os("/home/u"), ".config"), Some(PathBuf::from("/home/u/.config/mortar")));
    assert_eq!(user_dir(None, os("/home/u"), ".config"), Some(PathBuf::from("/home/u/.config/mortar")));
}

#[test]
fn neither_is_none() {
    assert_eq!(user_dir(None, None, ".config"), None);
    assert_eq!(user_dir(os(""), os(""), ".config"), None);
    assert_eq!(user_dir(os("rel"), None, ".local/state"), None);
}

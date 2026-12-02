//! user_dir: an absolute XDG folder wins; else the home folder's relative path; else None (SPEC-cli 01, the
//! tokens-saved record's folders; SPEC-platforms, "The home folder").

use std::ffi::OsStr;
use std::path::PathBuf;

use super::user_dir;

/// `<root>/<parts...>`, absolute on this platform: a path needs a drive to be absolute on Windows.
fn absolute(parts: &[&str]) -> PathBuf {
    let root = if cfg!(windows) { r"C:\" } else { "/" };
    parts.iter().fold(PathBuf::from(root), |path, part| path.join(part))
}

/// One case: its name, xdg, home, home_rel and the folder expected.
type Row<'a> = (&'a str, Option<&'a OsStr>, Option<&'a OsStr>, &'a str, Option<PathBuf>);

/// Paths are compared as text, so a '/' left inside a Windows path is a failure, not an equal component list.
#[test]
fn user_dir_picks_xdg_then_home_then_none() {
    let state = absolute(&["x", "state"]);
    let config = absolute(&["x", "config"]);
    let home = absolute(&["home", "u"]);
    let rows: Vec<Row> = vec![
        ("absolute state xdg", Some(state.as_os_str()), Some(home.as_os_str()), ".local/state",
            Some(absolute(&["x", "state", "ccwuji"]))),
        ("absolute config xdg, no home", Some(config.as_os_str()), None, ".config",
            Some(absolute(&["x", "config", "ccwuji"]))),
        ("relative xdg falls back to home", Some(OsStr::new("rel/state")), Some(home.as_os_str()), ".local/state",
            Some(absolute(&["home", "u", ".local", "state", "ccwuji"]))),
        ("empty xdg falls back to home", Some(OsStr::new("")), Some(home.as_os_str()), ".config",
            Some(absolute(&["home", "u", ".config", "ccwuji"]))),
        ("no xdg, home", None, Some(home.as_os_str()), ".config", Some(absolute(&["home", "u", ".config", "ccwuji"]))),
        ("no xdg, no home", None, None, ".config", None),
        ("empty xdg, empty home", Some(OsStr::new("")), Some(OsStr::new("")), ".config", None),
        ("relative xdg, no home", Some(OsStr::new("rel")), None, ".local/state", None),
    ];
    for (name, xdg, home, home_rel, expected) in rows {
        let got = user_dir(xdg, home, home_rel);
        assert_eq!(got.as_ref().map(|path| path.as_os_str()), expected.as_ref().map(|path| path.as_os_str()), "{name}");
    }
}

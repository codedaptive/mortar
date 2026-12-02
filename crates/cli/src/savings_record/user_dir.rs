//! Wuji's folder under one of the user's XDG base directories.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// `<xdg>/ccwuji` when `xdg` is an absolute path (the XDG Base Directory spec ignores a relative or empty one);
/// else `<home>/<home_rel>/ccwuji` when `home` is non-empty; else None. Config passes XDG_CONFIG_HOME and
/// ".config", state XDG_STATE_HOME and ".local/state". `home_rel` is joined one '/'-separated component at a time,
/// so the path uses the platform's own separator throughout (all backslashes on Windows).
pub fn user_dir(xdg: Option<&OsStr>, home: Option<&OsStr>, home_rel: &str) -> Option<PathBuf> {
    if let Some(xdg) = xdg.map(Path::new).filter(|path| path.is_absolute()) {
        return Some(xdg.join("ccwuji"));
    }
    let home = home.filter(|home| !home.is_empty())?;
    let under = home_rel.split('/').fold(PathBuf::from(home), |path, part| path.join(part));
    Some(under.join("ccwuji"))
}

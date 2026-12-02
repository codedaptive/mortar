//! The user's home folder, read from the process's environment.
//! No sibling test: it reads the process's environment. Its cases run through install, uninstall and the
//! tokens-saved record, whose tests set HOME_VAR to a folder they made.

use std::ffi::OsString;

use super::HOME_VAR;

/// The value of HOME_VAR (HOME, or USERPROFILE on Windows); None when it is unset or empty.
pub fn home_dir() -> Option<OsString> {
    std::env::var_os(HOME_VAR).filter(|home| !home.is_empty())
}

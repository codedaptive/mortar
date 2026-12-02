//! The name of the variable that holds the user's home folder on this platform.

/// `USERPROFILE` on Windows, `HOME` elsewhere (SPEC-platforms, "The home folder").
pub const HOME_VAR: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

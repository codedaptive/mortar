//! home: the user's home folder (SPEC-platforms, "The home folder"): HOME on macOS and Linux, USERPROFILE on
//! Windows, where HOME is never read.

mod home_dir;
mod home_var;

#[cfg(test)]
mod home_var_tests;

pub(crate) use home_dir::home_dir;
pub(crate) use home_var::HOME_VAR;

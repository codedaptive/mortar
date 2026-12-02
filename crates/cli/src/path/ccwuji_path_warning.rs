//! ccwuji_path_warning: the line `ccwuji guard install` adds when the first `ccwuji` on PATH is not Wuji: the guard
//! hooks run `ccwuji` by name (land's hook script is `exec ccwuji guard-hook <name>`), so they would run that
//! program, or find none. Pure.

use std::path::Path;

/// None when `first` (the first `ccwuji` on PATH) is Some and `same` (it is this build). Else one line naming that
/// `ccwuji`, or saying there is none, and naming `this` (this binary's path).
pub fn ccwuji_path_warning(first: Option<&Path>, this: &Path, same: bool) -> Option<String> {
    match first {
        Some(_) if same => None,
        Some(first) => Some(format!(
            "the first ccwuji on PATH is {}, not Wuji: the guard hooks would run that program; this binary is {}",
            first.display(),
            this.display()
        )),
        None => Some(format!(
            "no ccwuji is on PATH: the guard hooks would find none; this binary is {}",
            this.display()
        )),
    }
}

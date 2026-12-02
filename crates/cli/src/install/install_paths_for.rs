//! install_paths_for: The paths install writes under the home folder.

use std::env::consts::EXE_SUFFIX;
use std::path::Path;

use super::InstallPaths;

/// `.local/bin`, its `ccwuji` (`ccwuji.exe` on Windows), `.local/state/ccwuji` and the record under `home`. Each is
/// joined component by component, so every separator is the platform's own.
pub fn install_paths_for(home: &Path) -> InstallPaths {
    let bin_dir = home.join(".local").join("bin");
    let state_dir = home.join(".local").join("state").join("ccwuji");
    InstallPaths {
        ccwuji: bin_dir.join(format!("ccwuji{EXE_SUFFIX}")),
        record: state_dir.join("install.json"),
        bin_dir,
        state_dir,
    }
}

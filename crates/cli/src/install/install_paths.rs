//! The paths install writes under the home folder.
//! A bare type; install_paths_for_tests exercises it.

use std::path::PathBuf;

/// `bin_dir`: `~/.local/bin`. `ccwuji`: the placed binary, `~/.local/bin/ccwuji` (`ccwuji.exe` on Windows). `state_dir`:
/// `~/.local/state/ccwuji`. `record`: install's record, `~/.local/state/ccwuji/install.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPaths {
    pub bin_dir: PathBuf,
    pub ccwuji: PathBuf,
    pub state_dir: PathBuf,
    pub record: PathBuf,
}

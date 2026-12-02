//! install_paths_for: every path install writes, under the home folder given (SPEC-cli 07 items 1-2,
//! SPEC-platforms "Install and uninstall on Windows").

use std::path::{Path, PathBuf};

use super::{install_paths_for, InstallPaths};

/// The placed binary's file: `ccwuji.exe` on Windows, `ccwuji` elsewhere.
const BINARY: &str = if cfg!(windows) { "ccwuji.exe" } else { "ccwuji" };

fn under(home: &Path, parts: &[&str]) -> PathBuf {
    parts.iter().fold(home.to_path_buf(), |path, part| path.join(part))
}

#[test]
fn every_path_is_under_the_home_given() {
    for home in [Path::new("/home/ana"), Path::new("/tmp/h")] {
        assert_eq!(
            install_paths_for(home),
            InstallPaths {
                bin_dir: under(home, &[".local", "bin"]),
                ccwuji: under(home, &[".local", "bin", BINARY]),
                state_dir: under(home, &[".local", "state", "ccwuji"]),
                record: under(home, &[".local", "state", "ccwuji", "install.json"]),
            },
            "{}",
            home.display()
        );
    }
}

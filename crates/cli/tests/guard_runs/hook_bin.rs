//! hook_bin: a folder `<dir>/hook-bin` holding a program named `ccwuji` that is this build, for a PATH the installed
//! guard hooks search (their script runs `exec ccwuji guard-hook`). A fresh folder per call, so the hooks never find
//! a stale `ccwuji` some other PATH entry holds.
use std::{fs, path::{Path, PathBuf}};

/// Makes `<dir>/hook-bin` with `ccwuji` linked (Windows: copied) to the built ccwuji, and returns the folder.
pub fn hook_bin(dir: &Path) -> PathBuf {
    let bin = dir.join("hook-bin"); fs::create_dir(&bin).unwrap();
    // A symlink: Windows makes one only in Developer Mode or with admin rights, so there the binary is copied.
    #[cfg(unix)]
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_ccwuji"), bin.join("ccwuji")).unwrap();
    // The copy keeps ccwuji.exe's name, which git for Windows' sh finds by the bare name (SPEC-platforms, On Windows 4).
    #[cfg(not(unix))]
    fs::copy(env!("CARGO_BIN_EXE_ccwuji"), bin.join("ccwuji.exe")).unwrap();
    bin
}
